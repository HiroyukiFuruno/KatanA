import unittest
import subprocess
from unittest import mock

import impacted


WORKSPACE_PACKAGES = [
    {"name": "katana-core", "dependencies": []},
    {"name": "katana-platform", "dependencies": [{"name": "katana-core"}]},
    {
        "name": "katana-ui",
        "dependencies": [{"name": "katana-core"}, {"name": "katana-platform"}],
    },
    {"name": "katana-linter", "dependencies": []},
]
ALL_PACKAGES = {package["name"] for package in WORKSPACE_PACKAGES}


class ImpactedPackageTests(unittest.TestCase):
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

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["scripts/screenshot/src/main.rs"])
    @mock.patch.dict(impacted.os.environ, {}, clear=True)
    @mock.patch.object(impacted.platform, "system", return_value="Darwin")
    @mock.patch.object(impacted.subprocess, "run")
    def test_screenshot_changes_run_locked_check_and_test_with_warning_denials(
        self, run, _system, _paths
    ):
        run.return_value.returncode = 0
        self.assertEqual(impacted.run_screenshot_check(), 0)
        self.assertEqual(
            [call.args[0] for call in run.call_args_list],
            [
                [
                    "python3", "-B", "scripts/ci/isolated-test-config.py", "--", "env",
                    "CARGO_TARGET_DIR=target/screenshot-harness", "cargo", "check",
                    "--locked", "--release", "--manifest-path", "scripts/screenshot/Cargo.toml",
                    "--all-targets",
                ],
                [
                    "python3", "-B", "scripts/ci/isolated-test-config.py", "--", "env",
                    "CARGO_TARGET_DIR=target/screenshot-harness", "cargo", "test",
                    "--locked", "--release", "--manifest-path", "scripts/screenshot/Cargo.toml",
                    "--all-targets",
                ],
            ],
        )
        self.assertTrue(all(call.kwargs["env"]["RUSTFLAGS"] == "-D warnings" for call in run.call_args_list))

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["scripts/screenshot/src/main.rs"])
    @mock.patch.dict(impacted.os.environ, {"RUSTFLAGS": "--cfg existing_flag"}, clear=True)
    @mock.patch.object(impacted.platform, "system", return_value="Darwin")
    @mock.patch.object(impacted.subprocess, "run")
    def test_screenshot_check_appends_warning_denial_to_existing_macos_flags(
        self, run, _system, _paths
    ):
        run.return_value.returncode = 0
        self.assertEqual(impacted.run_screenshot_check(), 0)
        self.assertEqual(run.call_args_list[0].kwargs["env"]["RUSTFLAGS"], "--cfg existing_flag -D warnings")

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["scripts/screenshot/src/main.rs"])
    @mock.patch.dict(impacted.os.environ, {"KATANA_SCRATCH_DIR": "/tmp/katana-scratch"}, clear=True)
    @mock.patch.object(impacted.platform, "system", return_value="Linux")
    @mock.patch.object(impacted.subprocess, "run")
    def test_screenshot_changes_use_scratch_target_directory(self, run, _system, _paths):
        run.return_value.returncode = 0
        self.assertEqual(impacted.run_screenshot_check(), 0)
        self.assertEqual(
            run.call_args_list[0].args[0][5],
            "CARGO_TARGET_DIR=/tmp/katana-scratch/cargo-target/screenshot-harness",
        )

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["scripts/screenshot/src/main.rs"])
    @mock.patch.dict(impacted.os.environ, {}, clear=True)
    @mock.patch.object(impacted.platform, "system", return_value="Linux")
    @mock.patch.object(impacted.subprocess, "run")
    def test_screenshot_check_failure_skips_test_command(self, run, _system, _paths):
        run.return_value.returncode = 7
        self.assertEqual(impacted.run_screenshot_check(), 7)
        self.assertEqual(len(run.call_args_list), 1)
        self.assertIn("cargo", run.call_args_list[0].args[0])

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["README.md"])
    @mock.patch.object(impacted.subprocess, "run")
    def test_non_screenshot_changes_skip_independent_workspace_check(self, run, _paths):
        self.assertEqual(impacted.run_screenshot_check(), 0)
        run.assert_not_called()

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["scripts/screenshot/src/main.rs"])
    @mock.patch.dict(impacted.os.environ, {}, clear=True)
    @mock.patch.object(impacted.platform, "system", return_value="Linux")
    @mock.patch.object(impacted.subprocess, "run")
    def test_screenshot_changes_run_on_other_os_without_forced_warning_flags(
        self, run, _system, _paths
    ):
        run.return_value.returncode = 0
        self.assertEqual(impacted.run_screenshot_check(), 0)
        self.assertEqual(len(run.call_args_list), 2)
        self.assertNotIn("RUSTFLAGS", run.call_args_list[0].kwargs["env"])

    @mock.patch.object(impacted, "get_impacted_paths", return_value=["vendor/egui-wgpu/src/native_surface_size.rs"])
    @mock.patch.object(impacted.subprocess, "run")
    def test_vendor_changes_run_screenshot_check_for_direct_patches(self, run, _paths):
        run.return_value.returncode = 0
        self.assertEqual(impacted.run_screenshot_check(), 0)
        self.assertEqual(len(run.call_args_list), 2)
        self.assertIn("scripts/screenshot/Cargo.toml", run.call_args_list[0].args[0])


if __name__ == "__main__":
    unittest.main()
