from __future__ import annotations

from target_cache_fixtures import _commit, _environment, _fixture, _source_stable, build_cache_key, cache_identity, json, source_identity


class KeysCases:
    def test_key_is_stable_and_contains_no_raw_path_or_secret(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        key = build_cache_key(root, environment, "dev", ("external-fixture",), ("workspace",))
        self.assertEqual(key, build_cache_key(root, environment, "dev", ("external-fixture",), ("workspace",)))
        self.assertNotIn(str(root), key)
        self.assertNotIn("secret", key)

    def test_key_changes_for_target_flags_profile_features_and_selection(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        baseline = build_cache_key(root, environment, "dev", (), ("workspace",))
        for changed in (
            ({**environment, "CARGO_BUILD_TARGET": "aarch64-pc-windows-msvc"}, "dev", (), ("workspace",)),
            ({**environment, "RUSTFLAGS": "-C opt-level=2"}, "dev", (), ("workspace",)),
            ({**environment, "RUNNER_ARCH": "ARM64"}, "dev", (), ("workspace",)),
            ({**environment, "CARGO_TERM_COLOR": "always"}, "dev", (), ("workspace",)),
            (environment, "release", (), ("workspace",)),
            (environment, "dev", ("external-fixture",), ("workspace",)),
            (environment, "dev", (), ("ui-serial",)),
        ):
            self.assertNotEqual(baseline, build_cache_key(root, *changed))

    def test_dirty_unknown_and_missing_source_inputs_fail_closed(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        (root / "Cargo.lock").write_text("dirty\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            build_cache_key(root, environment, "dev", (), ("workspace",))
        temporary2, root2 = _fixture()
        self.addCleanup(temporary2.cleanup)
        with self.assertRaises(ValueError):
            build_cache_key(root2, {**_environment(root2), "CARGO_UNKNOWN_OPTION": "1"},
                            "dev", (), ("workspace",))
        (root2 / "Cargo.lock").unlink()
        with self.assertRaises(ValueError):
            build_cache_key(root2, _environment(root2), "dev", (), ("workspace",))

    def test_diagnostic_payload_records_inputs_without_environment_values(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root) | {"RUSTFLAGS": "secret-environment-value"}
        result = cache_identity(root, environment, "dev", (), ("workspace",), diagnostic_payload=True)
        self.assertTrue(result["cache_eligible"])
        self.assertEqual(result["environment_encoding"], "sha256-per-value")
        self.assertEqual(len(result["inputs"]["environment"]["RUSTFLAGS"]), 64)
        self.assertNotIn("secret-environment-value", json.dumps(result))
        self.assertNotIn(str(root), json.dumps(result))

    def test_untracked_and_invalid_options_fail_closed(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        (root / "untracked.txt").write_text("untracked\n", encoding="utf-8")
        result = cache_identity(root, environment, "dev", (), ("workspace",))
        self.assertFalse(result["cache_eligible"])
        self.assertEqual(result["key"], "")
        with self.assertRaises(ValueError):
            build_cache_key(root, environment, "", (), ("workspace",))
        with self.assertRaises(ValueError):
            build_cache_key(root, environment, "dev", ("\x00",), ("workspace",))
        with self.assertRaises(ValueError):
            build_cache_key(root, environment, "dev\x00", (), ("workspace",))

    def test_diagnostic_ci_paths_and_run_ids_do_not_change_key(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        first = {**environment, "RUNNER_NAME": "host-a", "RUNNER_TEMP": str(root / "tmp-a"),
                 "RUNNER_TOOL_CACHE": str(root / "tool-a"), "RUNNER_WORKSPACE": str(root / "ws-a"),
                 "RUNNER_ENVIRONMENT": "github-hosted", "KATANA_TEST_INVENTORY_ROOT": "run-a",
                 "GITHUB_RUN_ID": "1"}
        second = {**first, "RUNNER_NAME": "host-b", "RUNNER_TEMP": str(root / "tmp-b"),
                  "KATANA_TEST_INVENTORY_ROOT": "run-b", "GITHUB_RUN_ID": "2"}
        self.assertEqual(build_cache_key(root, first, "dev", (), ("workspace",)),
                         build_cache_key(root, second, "dev", (), ("workspace",)))

    def test_clean_committed_source_and_lock_changes_change_key(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        first = build_cache_key(root, environment, "dev", (), ("workspace",))
        (root / "Cargo.lock").write_text("lock-c\n", encoding="utf-8")
        _commit(root, "lock")
        second = build_cache_key(root, environment, "dev", (), ("workspace",))
        self.assertNotEqual(first, second)
        (root / "README.md").write_text("source\n", encoding="utf-8")
        _commit(root, "source")
        self.assertNotEqual(second, build_cache_key(root, environment, "dev", (), ("workspace",)))

    def test_source_change_during_tool_version_collection_disables_cache(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        before = source_identity(root)
        (root / "Cargo.lock").write_text("changed\n", encoding="utf-8")
        self.assertFalse(_source_stable(before, root))
