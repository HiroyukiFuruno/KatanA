from __future__ import annotations

from host_panel_fixtures import Path, contextlib, io, json, panel_module, tempfile, threading


class WatcherCases:
    def test_open_wait_returns_on_actual_watcher_ready_before_worker_finishes(self):
        ready_written = threading.Event()
        allow_finish = threading.Event()

        class FakeStatus:
            def __init__(self, path, log, stage, run, label):
                self.path = path
                self.log_path = log
                self.row = {"watch_id": "actual-unit-watch", "stage": stage, "label": label}

            def write(self, state, ready, **details):
                self.row.update({"state": state, "watcher_ready": ready, **details})
                self.path.write_text(json.dumps(self.row), encoding="utf-8")
                if ready:
                    ready_written.set()

            def close(self):
                return

        def open_stage(_args, _recorder, status, _label):
            status.write("watching_open", True, pid=123, start_identity="unit-start")
            allow_finish.wait(timeout=2)
            status.write("ready_observed", False, pid=123, start_identity="unit-start")

        panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
        panel.condition = threading.Condition()
        panel.failed = False
        panel.failure_code = ""
        panel.watcher_ready = False
        panel.watcher_id = None
        panel.watcher_row = None
        panel.worker_done = True
        panel.worker = None
        panel.worker_stage = "open"
        panel.current_label = "unit-cycle01-html"
        panel.current_cycle = 1
        panel.current_kind = "html"
        panel.run = Path("/unit-only")
        panel.recorder = object()
        temporary = tempfile.TemporaryDirectory(prefix="panel-status-")
        panel.output = Path(temporary.name)
        panel._stage_args = lambda stage: type("Args", (), {
            "status_file": panel.output / (stage + ".json"),
            "log_file": panel.output / (stage + ".log"),
        })()
        panel.watcher = type("FakeWatcher", (), {"Status": FakeStatus, "open_stage": open_stage})
        panel.worker = None

        try:
            panel._start_watch("open")
            self.assertTrue(ready_written.is_set())
            self.assertFalse(panel.worker_done)
            self.assertTrue(panel.watcher_ready)
            self.assertEqual(panel.watcher_id, "actual-unit-watch")
            allow_finish.set()
            panel._wait_worker()
            self.assertTrue(panel.worker_done)
            self.assertEqual(panel.phase, "operation_before")
        finally:
            allow_finish.set()
            panel.worker.join(timeout=2)
            temporary.cleanup()

    def test_watcher_failure_is_private_and_preserves_actual_diagnostic(self):
        class FakeStatus:
            def __init__(self, path, log, stage, run, label):
                self.path = path
                self.log_path = log
                self.row = {"stage": stage, "label": label, "watch_id": "watch-private"}

            def write(self, state, ready, **details):
                self.row.update({"state": state, "watcher_ready": ready, **details})
                encoded = json.dumps(self.row)
                self.path.write_text(encoded, encoding="utf-8")
                with self.log_path.open("a", encoding="utf-8") as stream:
                    stream.write(encoded + "\n")

            def close(self):
                return

        def fail_open(_args, _recorder, _status, _label):
            raise RuntimeError("diagnostic sample")

        with tempfile.TemporaryDirectory(prefix="panel-failure-") as name:
            panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
            panel.condition = threading.Condition()
            panel.failed = False
            panel.failure_code = ""
            panel.watcher_ready = False
            panel.watcher_id = None
            panel.watcher_row = None
            panel.worker_done = True
            panel.worker = None
            panel.worker_stage = "open"
            panel.current_label = "unit-cycle01-html"
            panel.current_cycle = 1
            panel.current_kind = "html"
            panel.current_operation = None
            panel.panel_id = "panel-unit"
            panel.position = 0
            panel.run = Path("/unit-only")
            panel.recorder = object()
            panel.output = Path(name)
            panel._stage_args = lambda stage: type("Args", (), {
                "status_file": panel.output / (stage + ".json"),
                "log_file": panel.output / (stage + ".log"),
            })()
            panel.watcher = type("FakeWatcher", (), {"Status": FakeStatus, "open_stage": fail_open})
            error_output = io.StringIO()
            with contextlib.redirect_stderr(error_output):
                panel._worker_status("open", panel.current_label)
            saved = json.loads((panel.output / "open.json").read_text(encoding="utf-8"))
            logged = (panel.output / "open.log").read_text(encoding="utf-8")
            self.assertEqual(saved["state"], "failed")
            self.assertEqual(saved["error_type"], "RuntimeError")
            self.assertIn("diagnostic sample", saved["error"])
            self.assertIn("diagnostic sample", logged)
            self.assertIn("RuntimeError: diagnostic sample", error_output.getvalue())
            self.assertEqual(set(panel._view()), {"id", "cycle", "kind", "state", "operation",
                                                  "actual_watcher_ready", "watcher_id"})
