from __future__ import annotations

from impacted_fixtures import ALL_PACKAGES, WORKSPACE_PACKAGES, impacted, mock, subprocess


class PackagesCases:
    def determine_for(self, changed_paths):
        with (
            mock.patch.object(
                impacted,
                "get_workspace_members",
                return_value=(WORKSPACE_PACKAGES, {"nodes": []}),
            ),
            mock.patch.object(impacted, "get_git_diff", return_value=changed_paths),
        ):
            return set(impacted.determine_impacted_packages())

    def test_git_diff_combines_committed_worktree_and_untracked_paths(self):
        outputs = {
            ("git", "diff", "--name-only", "origin/master...HEAD"): "scripts/release/check.sh\nREADME.md\n",
            ("git", "diff", "--name-only", "HEAD"): "scripts/screenshot/src/main.rs\nREADME.md\n",
            ("git", "ls-files", "--others", "--exclude-standard"): "scripts/screenshot/src/new.rs\n",
        }

        def run(command, **_kwargs):
            return subprocess.CompletedProcess(command, 0, outputs[tuple(command)], "")

        with mock.patch.object(impacted.subprocess, "run", side_effect=run):
            self.assertEqual(
                impacted.get_git_diff(),
                ["README.md", "scripts/release/check.sh", "scripts/screenshot/src/main.rs",
                 "scripts/screenshot/src/new.rs"],
            )

    def test_git_diff_propagates_origin_comparison_failure(self):
        def run(command, **_kwargs):
            if command == ["git", "diff", "--name-only", "origin/master...HEAD"]:
                raise subprocess.CalledProcessError(128, command)
            raise AssertionError(f"unexpected command after origin failure: {command}")

        with mock.patch.object(impacted.subprocess, "run", side_effect=run):
            with self.assertRaises(subprocess.CalledProcessError):
                impacted.get_git_diff()

    def test_git_diff_propagates_worktree_and_untracked_failures(self):
        origin = ["git", "diff", "--name-only", "origin/master...HEAD"]
        worktree = ["git", "diff", "--name-only", "HEAD"]
        untracked = ["git", "ls-files", "--others", "--exclude-standard"]
        for failed, outputs in (
            (worktree, {tuple(origin): "committed.rs\n"}),
            (untracked, {tuple(origin): "committed.rs\n", tuple(worktree): "local.rs\n"}),
        ):
            with self.subTest(failed=failed):
                def run(command, **_kwargs):
                    if command == failed:
                        raise subprocess.CalledProcessError(128, command)
                    return subprocess.CompletedProcess(command, 0, outputs[tuple(command)], "")

                with mock.patch.object(impacted.subprocess, "run", side_effect=run):
                    with self.assertRaises(subprocess.CalledProcessError):
                        impacted.get_git_diff()

    @mock.patch.object(impacted, "get_full_cargo_metadata")
    def test_vendor_package_changes_use_resolved_workspace_dependents(self, metadata):
        metadata.return_value = {
            "workspace_root": "/repo",
            "workspace_members": ["katana-core", "katana-ui"],
            "packages": [
                {"id": "katana-core", "name": "katana-core", "manifest_path": "/repo/crates/katana-core/Cargo.toml"},
                {"id": "katana-ui", "name": "katana-ui", "manifest_path": "/repo/crates/katana-ui/Cargo.toml"},
                {"id": "vendor-markdown", "name": "egui_commonmark_backend", "manifest_path": "/repo/vendor/egui_commonmark_upstream/egui_commonmark_backend/Cargo.toml"},
                {"id": "vendor-markdown-adapter", "name": "egui_commonmark", "manifest_path": "/repo/vendor/egui_commonmark_upstream/egui_commonmark/Cargo.toml"},
            ],
            "resolve": {"nodes": [
                {"id": "katana-core", "dependencies": []},
                {"id": "katana-ui", "dependencies": ["katana-core", "vendor-markdown-adapter"]},
                {"id": "vendor-markdown", "dependencies": []},
                {"id": "vendor-markdown-adapter", "dependencies": ["vendor-markdown"]},
            ]},
        }
        self.assertEqual(
            self.determine_for(["vendor/egui_commonmark_upstream/egui_commonmark_backend/src/lib.rs"]),
            {"katana-ui"},
        )
        metadata.assert_called_once()

    @mock.patch.object(impacted, "get_full_cargo_metadata")
    def test_unknown_vendor_changes_keep_global_workspace_impact(self, metadata):
        metadata.return_value = {
            "workspace_root": "/repo",
            "workspace_members": ["katana-core", "katana-platform", "katana-ui", "katana-linter"],
            "packages": [
                {"id": "katana-core", "name": "katana-core", "manifest_path": "/repo/crates/katana-core/Cargo.toml"},
                {"id": "katana-platform", "name": "katana-platform", "manifest_path": "/repo/crates/katana-platform/Cargo.toml"},
                {"id": "katana-ui", "name": "katana-ui", "manifest_path": "/repo/crates/katana-ui/Cargo.toml"},
                {"id": "katana-linter", "name": "katana-linter", "manifest_path": "/repo/crates/katana-linter/Cargo.toml"},
            ],
            "resolve": {"nodes": []},
        }
        self.assertEqual(self.determine_for(["vendor/shared/README.md"]), ALL_PACKAGES)
        self.assertEqual(self.determine_for(["vendor/egui_commonmark_upstream/Cargo.toml"]), ALL_PACKAGES)

    @mock.patch.object(impacted, "get_full_cargo_metadata", side_effect=subprocess.CalledProcessError(1, "cargo metadata"))
    def test_vendor_metadata_failure_keeps_global_workspace_impact(self, _metadata):
        self.assertEqual(self.determine_for(["vendor/egui_commonmark_upstream/src/lib.rs"]), ALL_PACKAGES)

    def test_screenshot_only_changes_do_not_impact_workspace_packages(self):
        self.assertEqual(self.determine_for(["scripts/screenshot/src/main.rs"]), set())

    def test_mixed_screenshot_and_script_changes_keep_global_workspace_impact(self):
        self.assertEqual(
            self.determine_for(["scripts/screenshot/src/main.rs", "scripts/release/check.sh"]),
            ALL_PACKAGES,
        )

    def test_mixed_screenshot_and_core_changes_keep_reverse_dependencies(self):
        self.assertEqual(
            self.determine_for(["scripts/screenshot/src/main.rs", "crates/katana-core/src/lib.rs"]),
            {"katana-core", "katana-platform", "katana-ui"},
        )

    def test_core_changes_include_reverse_dependencies(self):
        self.assertEqual(
            self.determine_for(["crates/katana-core/src/lib.rs"]),
            {"katana-core", "katana-platform", "katana-ui"},
        )

    def test_readme_only_changes_impact_no_packages(self):
        self.assertEqual(self.determine_for(["README.md"]), set())
