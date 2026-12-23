from __future__ import annotations

from host_controller_fixtures import HERE, HostEvidenceError, Path, controller, copy, git_source_identity, patch, provenance, repository, subprocess, tempfile, verify_controller_scope


class GitSourcesCases:
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name).resolve()
        repository(self.root, "v0.22.47")
        self.git("config", "core.autocrlf", "false")
        for name in ("Cargo.toml", "Cargo.lock"):
            path = self.root/name
            path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))
        self.path = "scripts/release/postpublication_controller_scope.py"
        self.write(self.path, "published verification helper\n")
        for name in ("document_host_transcript.py", "document_host_acceptance.py", "process_memory_sampler.py"):
            self.write("scripts/release/"+name, (HERE/name).read_text(encoding="utf-8"))
        self.commit()
        self.published = self.git("rev-parse", "HEAD")
        self.source = git_source_identity(self.root, self.published)
        self.anchor = patch.object(controller, "PUBLISHED_SOURCE", self.published)
        self.anchor.start()
        self.write(self.path, "reviewed verification helper\n")
        self.commit()
        self.commit_id = self.git("rev-parse", "HEAD")

    def tearDown(self):
        self.anchor.stop()
        self.temp.cleanup()

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), "-c", "core.hooksPath=/dev/null",
                               "-c", "user.name=Host Controller Unit", "-c", "user.email=unit@example.invalid",
                               *args], check=True, capture_output=True, text=True).stdout.strip()

    def write(self, path, text):
        target = self.root/path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")

    def commit(self):
        self.git("add", ".")
        self.git("commit", "-q", "-m", "synthetic controller unit")

    def binding(self):
        return controller.verify_controller(self.root, self.published, self.commit_id)

    def test_published_product_and_controller_have_distinct_complete_git_identities(self):
        binding = self.binding()
        self.assertEqual(binding["published_source"], self.published)
        self.assertEqual(binding["controller_commit"], self.commit_id)
        self.assertNotEqual(self.source["source_tree_sha256"], binding["controller_source_tree_sha256"])
        self.assertEqual(controller.verify_binding(self.root, self.source, binding), binding)
        with self.assertRaises(HostEvidenceError):
            provenance(self.root, self.source)
        self.assertEqual(provenance(self.root, self.source, controller=binding), self.source)
        admitted = verify_controller_scope(self.root, self.published)
        self.assertEqual(admitted["published_source"], self.published)
        self.assertEqual(admitted["controller_commit"], self.commit_id)

    def test_later_records_head_can_differ_but_source_must_equal_c(self):
        binding = self.binding()
        self.write("evidence/releases/v0.22.47/unit-record.txt", "unit record only\n")
        self.commit()
        self.assertNotEqual(self.git("rev-parse", "HEAD"), self.commit_id)
        self.assertEqual(controller.verify_binding(self.root, self.source, binding), binding)
        self.write(self.path, "unreviewed later source\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "differs from selected controller"):
            controller.verify_binding(self.root, self.source, binding)

    def test_compiled_build_workflow_lock_assets_and_unknown_scripts_are_rejected(self):
        for path in ("crates/main.rs", "assets/fixture.txt", ".github/workflows/new.yml", "Cargo.lock",
                     "scripts/screenshot/run.sh", "scripts/release/arbitrary.py", "docs/unknown.md"):
            with self.subTest(path=path), self.assertRaisesRegex(HostEvidenceError, "outside approved"):
                controller.validate_paths([path])

    def test_real_unknown_source_commit_is_rejected(self):
        self.write("crates/new.rs", "fn changed() {}\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "outside approved"):
            controller.verify_controller(self.root, self.published)

    def test_dirty_and_untracked_source_are_rejected(self):
        self.write(self.path, "dirty\n")
        with self.assertRaisesRegex(HostEvidenceError, "must be committed"):
            self.binding()
        self.write(self.path, "reviewed verification helper\n")
        self.write("scripts/untracked.py", "untracked\n")
        with self.assertRaisesRegex(HostEvidenceError, "must be committed"):
            self.binding()

    def test_checkout_line_ending_filters_cannot_hide_different_runtime_bytes(self):
        self.git("config", "core.autocrlf", "true")
        (self.root/self.path).write_bytes(b"reviewed verification helper\r\n")
        self.assertEqual(self.git("diff", "--name-only", "HEAD"), "")
        with self.assertRaisesRegex(HostEvidenceError, "checkout bytes differ"):
            self.binding()

    def test_binding_tampering_and_foreign_p_are_rejected(self):
        original = self.binding()
        for field, value in (("schema", "unknown"), ("published_source", "0"*40),
                             ("controller_commit", self.published), ("controller_source_tree_sha256", "0"*64)):
            with self.subTest(field=field), self.assertRaises((HostEvidenceError, subprocess.SubprocessError)):
                controller.verify_binding(self.root, self.source, original | {field:value})
        for field in self.source:
            changed = copy.deepcopy(self.source)
            changed[field] = {} if field == "published_dependencies" else "0"*64
            with self.subTest(source_field=field), self.assertRaises(ValueError):
                controller.verify_binding(self.root, changed, original)

    def test_git_symlink_in_allowed_path_is_rejected(self):
        target = self.root/"tmp/link-target"
        target.parent.mkdir()
        target.write_bytes(b"missing")
        blob = self.git("hash-object", "-w", str(target))
        self.git("update-index", "--cacheinfo", "120000,"+blob+","+self.path)
        self.git("commit", "-q", "-m", "synthetic Git symlink")
        with self.assertRaisesRegex(HostEvidenceError, "regular committed file"):
            controller.verify_controller(self.root, self.published)

    def test_deleted_allowed_path_is_rejected(self):
        (self.root/self.path).unlink()
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "regular committed file"):
            controller.verify_controller(self.root, self.published)

    def test_git_mode_change_in_allowed_path_is_rejected(self):
        self.git("update-index", "--chmod=+x", self.path)
        self.git("commit", "-q", "-m", "synthetic mode change")
        with self.assertRaisesRegex(HostEvidenceError, "file mode changed"):
            controller.verify_controller(self.root, self.published)
