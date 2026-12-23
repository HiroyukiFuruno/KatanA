from __future__ import annotations

from host_controller_fixtures import HERE, HostEvidenceError, ast, controller, hashlib, json, module


class HeartbeatCases:
    def test_protected_timing_memory_and_sampler_functions_are_immutable(self):
        for name, original, changed in (
            ("document_host_transcript.py", "196608", "196609"),
            ("document_host_transcript.py", "5000", "5001"),
            ("document_host_acceptance.py", "15000", "15001"),
            ("process_memory_sampler.py", "DARWIN_PHYSICAL_FOOTPRINT_OFFSET)[0]", "DARWIN_RESIDENT_SIZE_OFFSET)[0]"),
            ("process_memory_sampler.py", "DARWIN_PHYSICAL_FOOTPRINT_OFFSET = 72", "DARWIN_PHYSICAL_FOOTPRINT_OFFSET = 73"),
            ("process_memory_sampler.py", '"rss_bytes": None', '"rss_bytes": 0'),
            ("document_host_processes.py", 'require(not result["children"],', 'require(True,'),
            ("collect-document-host-memory.py", "default=1200", "default=1201"),
        ):
            raw = (HERE/name).read_bytes()
            mutated = raw.replace(original.encode(), changed.encode(), 1)
            self.assertNotEqual(raw, mutated)
            with self.subTest(name=name, value=original), self.assertRaises(HostEvidenceError):
                controller.validate_protected_contracts("scripts/release/"+name, raw, mutated)

    def test_heartbeat_constants_are_immutable(self):
        path = "scripts/release/document_host_heartbeat.py"
        raw = (HERE/"document_host_heartbeat.py").read_bytes()
        for original, changed in (("200_000_000", "200_000_001"),
                                  ("READ_RETRIES = 3", "READ_RETRIES = 4"),
                                  ("READ_RETRY_SECONDS = 0.05", "READ_RETRY_SECONDS = 0.06")):
            with self.subTest(original=original), self.assertRaisesRegex(HostEvidenceError, "constants changed"):
                controller.validate_protected_contracts(path, raw, raw.replace(original.encode(), changed.encode(), 1))
        with self.assertRaisesRegex(HostEvidenceError, "constants changed"):
            controller.validate_protected_contracts(path, raw, raw+b"\nREAD_RETRIES = 3\n")

    def test_entire_heartbeat_verify_function_is_immutable(self):
        path = "scripts/release/document_host_heartbeat.py"
        raw = (HERE/"document_host_heartbeat.py").read_bytes()
        tree = ast.parse(raw)
        function = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "verify")
        function.body.append(ast.Pass())
        with self.assertRaisesRegex(HostEvidenceError, "contract changed: verify"):
            controller.validate_protected_contracts(path, raw, ast.unparse(tree).encode())
        with self.assertRaisesRegex(HostEvidenceError, "missing or duplicated: verify"):
            controller.validate_protected_contracts(path, raw, raw+b"\ndef verify():\n    pass\n")

    def test_entire_heartbeat_observer_class_is_immutable(self):
        path = "scripts/release/document_host_heartbeat.py"
        raw = (HERE/"document_host_heartbeat.py").read_bytes()
        tree = ast.parse(raw)
        observer = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "HeartbeatObserver")
        observer.body.append(ast.Pass())
        for mutated in (ast.unparse(tree).encode(), raw.replace(b"stop_event.wait(0.1)", b"stop_event.wait(0.2)")):
            with self.subTest(mutated=mutated[-80:]), self.assertRaisesRegex(HostEvidenceError, "poll/lifecycle contract changed"):
                controller.validate_protected_contracts(path, raw, mutated)
        with self.assertRaisesRegex(HostEvidenceError, "observer missing or duplicated"):
            controller.validate_protected_contracts(path, raw, raw+b"\nclass HeartbeatObserver:\n    pass\n")

    def test_heartbeat_reader_only_change_preserves_protected_contracts(self):
        path = "scripts/release/document_host_heartbeat.py"
        raw = (HERE/"document_host_heartbeat.py").read_bytes()
        mutated = raw.replace(b"before = os.fstat(handle.fileno())", b"before = os.fstat(handle.fileno())\n                pass", 1)
        self.assertNotEqual(raw, mutated)
        controller.validate_protected_contracts(path, raw, mutated)

    def test_heartbeat_correction_adds_only_the_two_approved_closure_paths(self):
        controller.validate_paths(["scripts/release/document_host_heartbeat.py", "scripts/release/test-document-host-acceptance.py"])
        self.assertEqual(len(controller.HOST_CONTROLLER_PATHS), 30)

    def test_native_after_snapshot_stays_at_actual_c_but_records_verification_can_move(self):
        snapshot = module("_unit_controller_snapshot", "record-document-host-snapshot.py")
        binding = self.binding()
        stage = self.root/"tmp/stage"
        stage.mkdir(parents=True)
        main, worker, archive = (stage/name for name in ("main", "worker", "archive"))
        for path in (main, worker, archive):
            path.write_bytes(path.name.encode())
        bundle = {"provenance":self.source, "controller":binding, "target":"macos-arm64",
                  "main_path":str(main), "worker_path":str(worker),
                  "main_sha256":hashlib.sha256(main.read_bytes()).hexdigest(),
                  "sidecar_sha256":hashlib.sha256(worker.read_bytes()).hexdigest(),
                  "archive_sha256":hashlib.sha256(archive.read_bytes()).hexdigest()}
        bundle_path=stage/"bundle.json"
        bundle_path.write_text(json.dumps(bundle), encoding="utf-8")
        run, profile = stage/"run", stage/"config"
        run.mkdir();profile.mkdir()
        (run/"app.exit").write_text("0\n", encoding="utf-8")
        snapshot.run_snapshot(self.root, run, bundle_path, archive, profile, "after")
        self.assertEqual((run/"head.after").read_text(encoding="utf-8").strip(), self.commit_id)
        self.assertEqual(json.loads((run/"source-identity.after.json").read_text(encoding="utf-8")), self.source)
        self.assertEqual(json.loads((run/"controller-identity.after.json").read_text(encoding="utf-8")), binding)
        self.write("docs/unit-record.txt", "record only\n");self.commit()
        self.assertEqual(controller.verify_binding(self.root, self.source, binding), binding)
        with self.assertRaisesRegex(HostEvidenceError, "native run HEAD"):
            snapshot.run_snapshot(self.root, run, bundle_path, archive, profile, "after")
