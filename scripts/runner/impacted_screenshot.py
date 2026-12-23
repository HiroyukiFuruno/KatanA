from __future__ import annotations

from impacted_fixtures import impacted, mock


class ScreenshotCases:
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
