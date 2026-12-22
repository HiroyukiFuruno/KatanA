from __future__ import annotations

from host_acceptance_fixtures import HostEvidenceError, Path, assessments, copy, decode, digest, fixture, hashlib, reference, same_source_content, tempfile, test_sha, validate


class OperationCases:
    def test_close_and_exit_limits_are_not_exempt(self):
        self.reject(lambda item: item["cases"][0].update(close_ms=5000.001))
        self.reject(lambda item: item.update(exit_observed_at="2026-10-25T00:00:09.200001+00:00"))
        self.reject(lambda item: item.update(exit_code=1))

    def test_docx_xlsx_and_html_timing_cannot_use_pptx_exception(self):
        for fmt in ("docx", "xlsx"):
            with self.subTest(fmt=fmt):
                self.reject(lambda item: item["cases"][1].update(ready_ms=15001), fmt)
        self.reject(lambda item: item["cases"][0].update(ready_ms=60001))
        for value in (0, True, float("nan"), float("inf")):
            self.reject(lambda item: item["cases"][0].update(ready_ms=value))
        def zero_with_matching_timestamps(item):
            for case in item["cases"]:
                case["ready_ms"] = 0
                case["ready_at"] = case["open_started_at"]
        self.reject(zero_with_matching_timestamps)

    def test_every_cycle_must_bind_the_actual_loaded_input(self):
        self.reject(lambda item: item["cases"][15]["render_observation"].update(source_revision="sha256:"+"0"*64))
        self.reject(lambda item: item["cases"][14]["render_observation"]["loaded_source"].update(preview_input_fnv1a64="0"*16))
        self.reject(lambda item: item["cases"][14]["render_observation"]["loaded_source"].update(last_imported_disk_fnv1a64="0"*16))

    def test_continuous_heartbeat_is_not_a_case_end_sequence(self):
        self.reject(lambda item: item.update(heartbeat_observations=[]))
        self.reject(lambda item: item["heartbeat_observations"].__delitem__(slice(10, 14)))
        def stall(item):
            for observed in item["heartbeat_observations"][1:5]:
                observed["frame"] = 1
                observed["sha256"] = hashlib.sha256(b"first-frame\nframe=1\n").hexdigest()
        self.reject(stall)

    def test_universal_bundle_cannot_relabel_selected_launch_slice(self):
        self.reject(lambda item: item.update(target="macos-x86_64"))
        self.reject(lambda item: item["launch"].update(requested_slice="x86_64"))

    def test_html_scroll_reload_and_dirty_source_are_actual_bound_operations(self):
        for name, mutate in (("scroll", lambda value: value["after"].update(scroll_y=0)),
                             ("reload", lambda value: value["after"].update(session=1, frame_session=1)),
                             ("dirty_source", lambda value: value["after"]["loaded_source"].update(dirty=False))):
            item = self.operation_fixture(name)
            mutate(item["operations"][0])
            with self.subTest(name=name), self.assertRaises(HostEvidenceError):
                validate(item)

    def test_office_navigation_and_single_item_reasons_are_distinct(self):
        item = self.operation_fixture("page", "office")
        item["operations"][0]["after"]["frame"]["active_index"] = 0
        with self.assertRaises(HostEvidenceError):
            validate(item)
        item = self.operation_fixture("single_item", "office")
        for side in ("before", "after"):
            item["operations"][0][side]["frame"]["item_count"] = 2
        with self.assertRaises(HostEvidenceError):
            validate(item)

    def test_operation_cannot_alias_another_run_generation_or_interval(self):
        for key, replacement in (("run_id", "different-run"), ("pid", 999), ("generation", 999),
                                 ("adapter_instance_id", 999), ("seq_after", 999)):
            item = self.operation_fixture("scroll")
            item["operations"][0][key] = replacement
            with self.subTest(key=key), self.assertRaises(HostEvidenceError):
                validate(item)

    def test_debug_false_is_not_a_new_requirement_but_values_are_exact(self):
        item = fixture()
        item["settings"]["debug"] = False
        validate(item)
        for field in ("malloc_inspector", "vmmap_inspector", "heap_inspector", "protections_disabled", "personal_profile_changed", "clean_machine"):
            self.reject(lambda value: value["settings"].__setitem__(field, True))
        self.reject(lambda value: value["settings"].update(debug="false"))

    def test_source_content_and_build_commit_are_distinct(self):
        source = fixture()["provenance"]
        same = dict(source, source_commit="b"*40)
        self.assertTrue(same_source_content(source, same))
        self.assertFalse(same_source_content(source, dict(same, cargo_lock_sha256=test_sha("changed"))))

    def test_duplicate_json_fields_and_nan_rejected(self):
        for raw in (b'{"x":1,"x":2}', b'{"x":NaN}'):
            with self.assertRaises(HostEvidenceError):
                decode(raw)

    def test_public_references_must_be_read_and_rehashed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "openspec/changes/test/evidence/test.json"
            path.parent.mkdir(parents=True)
            path.write_bytes(b'{"synthetic_unit_test_only":true}')
            ref = {"path": path.relative_to(root).as_posix(), "sha256": digest(path.read_bytes())}
            reference(root, ref, "UT")
            for changed in (dict(ref, path="tmp/private.json"), dict(ref, path="../outside.json"), dict(ref, sha256="0"*64)):
                with self.assertRaises(HostEvidenceError):
                    reference(root, changed, "UT")
            path.unlink()
            path.symlink_to(root / "missing-private.json")
            with self.assertRaises(HostEvidenceError):
                reference(root, ref, "UT")

    def test_unmeasured_upstream_cannot_be_score95_or_passed(self):
        value = {"chrome_html": {"owner": "KRR", "issue": "https://github.com/HiroyukiFuruno/katana-render-runtime/issues/106",
                                 "status": "not_evaluated", "score": None, "observation": "reference_unavailable", "measurement": None},
                 "office_independent_95": {"owner": "KDV", "issue": "https://github.com/HiroyukiFuruno/katana-document-viewer/issues/58",
                                           "status": "not_evaluated", "score": None, "observation": "independent_95_incomplete", "measurement": None}}
        assessments(Path("/not-read-for-unmeasured-assessment"), value)
        for field, replacement in (("score", 95), ("status", "passed"), ("owner", "unknown"), ("observation", "measured_difference")):
            changed = copy.deepcopy(value)
            changed["chrome_html"][field] = replacement
            with self.assertRaises(HostEvidenceError):
                assessments(Path("/not-read-for-unmeasured-assessment"), changed)
