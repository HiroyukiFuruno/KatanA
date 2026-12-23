from __future__ import annotations

from host_panel_fixtures import Mock, Path, panel_module, threading


class SequenceCases:
    def test_twenty_case_sequence_finishes_cycle_ten_html_then_office_before_quit(self):
        panel = panel_module.DocumentHostPanel.__new__(panel_module.DocumentHostPanel)
        panel.condition = threading.Condition()
        panel.action_lock = threading.Lock()
        panel.failed = False
        panel.failure_code = ""
        panel.sequence = [(cycle, kind) for cycle in range(1, 11) for kind in ("html", "office")]
        panel.position = -1
        panel.current_cycle = None
        panel.current_kind = None
        panel.current_label = None
        panel.current_operation = None
        panel.phase = "cold"
        panel.run = Path("/unit-only")
        panel.panel_id = "unit-panel-identity"
        panel.watcher_row = None
        panel.watcher_ready = False
        panel.watcher_id = None
        panel.worker = None
        panel.worker_stage = None
        panel.worker_done = True
        panel.recorder = Mock()
        panel.recorder.validate_label.side_effect = lambda _prefix, cycle, kind: f"cycle{cycle:02}-{kind}"
        panel._verify_invariants = Mock()

        def choose_operation():
            if panel.current_kind == "html":
                return {1: "scroll", 2: "reload"}.get(panel.current_cycle)
            return "slide" if panel.current_cycle == 1 else None

        panel._choose_operation = choose_operation
        panel._capture_operation = Mock()
        starts = []

        def start_watch(stage):
            starts.append((panel.current_cycle, panel.current_kind, stage))
            panel.worker = object()
            panel.worker_stage = stage
            panel.worker_done = True
            panel.watcher_ready = True
            panel.watcher_id = f"watch-{len(starts)}"
            panel.watcher_row = {"state": "watching_open" if stage == "open" else "watching_closed"}

        panel._start_watch = start_watch

        panel.action("cold")
        for index, (cycle, kind) in enumerate(panel.sequence[:-1]):
            if index:
                panel.action("open")
            self.assertEqual((panel.current_cycle, panel.current_kind), (cycle, kind))
            if index == 0:
                panel.action("open")
            if panel._requires_operation():
                result = panel.action("operation-before")
                self.assertIn(result["operation"], panel_module.OPERATION_NAMES)
                panel.action("operation-after")
            panel.action("close")
            result = panel.action("status")
            self.assertTrue(result["state"].startswith("finished/"))

        self.assertEqual(panel.view()["cycle"], 10)
        self.assertEqual(panel.view()["kind"], "html")
        self.assertEqual(panel.phase, "finished")
        html = panel_module._page(32123, "unit-csrf")
        self.assertIn("!(d.cycle===10&&d.kind==='office')", html)
        self.assertIn("d.cycle===10&&d.kind==='office'", html)
        self.assertIn("phase==='finished'&&b.dataset.action==='quit-start'", html)
        self.assertIn("phase==='finished'&&b.dataset.action==='open'", html)

        panel.action("open")
        self.assertEqual((panel.current_cycle, panel.current_kind), (10, "office"))
        panel.action("close")
        finished = panel.action("status")
        self.assertEqual((finished["cycle"], finished["kind"], panel.phase), (10, "office", "finished"))
        panel.action("quit-start")
        self.assertEqual(panel.phase, "done")
        self.assertEqual(sum(stage == "open" for _, _, stage in starts), 20)
        self.assertEqual(sum(stage == "close" for _, _, stage in starts), 20)
        self.assertEqual(panel._capture_operation.call_count, 6)
