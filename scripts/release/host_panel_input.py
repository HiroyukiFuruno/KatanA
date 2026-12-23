from __future__ import annotations

from host_panel_fixtures import Mock, Path, panel_module, sys, tempfile, threading


class InputCases:
    def test_cli_path_requires_existing_absolute_non_symlink(self):
        with tempfile.TemporaryDirectory(prefix="panel-path-") as name:
            path = Path(name) / "input"
            path.write_text("fixture", encoding="utf-8")
            self.assertEqual(panel_module.validate_cli_path(path, "input"), path.resolve())
            with self.assertRaises(panel_module.PanelError):
                panel_module.validate_cli_path(Path("relative"), "input")
            link = path.with_name("input-link")
            try:
                link.symlink_to(path)
            except OSError as error:
                if sys.platform == "win32" and getattr(error, "winerror", None) == 1314:
                    self.skipTest("Windows symlink privilege is unavailable in this runner")
                raise
            with self.assertRaises(panel_module.PanelError):
                panel_module.validate_cli_path(link, "input")

    def test_view_exposes_only_a_whitelisted_operation(self):
        panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
        panel.condition = threading.Condition()
        panel.current_cycle = 1
        panel.current_kind = "html"
        panel.phase = "operation_after"
        panel.current_operation = "../../private/input"
        panel.watcher_row = None
        panel.watcher_ready = False
        panel.watcher_id = None
        panel.panel_id = "panel-id"
        panel.position = 0
        panel.sequence = [(1, "html")]
        self.assertIsNone(panel.view()["operation"])
        panel.current_operation = "scroll"
        self.assertEqual(panel.view()["operation"], "scroll")

    def test_close_uses_original_separate_postclosed_sample_timeout(self):
        panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
        panel.run = Path("/unit-only")
        panel.output = Path("/unit-output")
        panel.current_label = "unit-cycle01-office"
        panel.current_cycle = 1
        panel.current_kind = "office"
        panel.panel_id = "unit-panel-identity"
        args = panel._stage_args("close")
        self.assertEqual(args.sample_timeout_seconds, 300.0)

    def test_recorder_failure_is_terminal_and_cannot_be_retried(self):
        panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
        panel.action_lock = threading.Lock()
        panel.condition = threading.Condition()
        panel.failed = False
        panel.failure_code = ""
        panel.phase = "cold"
        panel.recorder = Mock()
        panel.recorder.observe_cold.side_effect = RuntimeError("simulated recorder failure")
        panel.run = Path("/unit-only")
        panel.sequence = [(1, "html"), (1, "office")]
        panel.position = -1
        panel.current_cycle = None
        panel.current_kind = None
        panel.current_label = None
        panel.panel_id = "unit-panel-identity"
        panel.watcher_ready = False
        panel.watcher_id = None
        panel.worker = None
        panel._verify_invariants = Mock()
        with self.assertRaisesRegex(panel_module.PanelError, "case_failed"):
            panel.action("cold")
        self.assertTrue(panel.failed)
        with self.assertRaisesRegex(panel_module.PanelError, "case_failed"):
            panel.action("cold")
        panel.recorder.observe_cold.assert_called_once()
