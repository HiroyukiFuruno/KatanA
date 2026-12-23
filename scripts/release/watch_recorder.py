from __future__ import annotations

import inspect
from watch_fixtures import IsolatedWatchTmp, Path, WATCH, WATCH_PATH, ast, tempfile, unittest


class RecorderBoundaryTests(IsolatedWatchTmp, unittest.TestCase):
    def test_open_outputs_refuse_any_existing_recorder_file(self):
        with tempfile.TemporaryDirectory(prefix="watch-run-", dir=WATCH.TMP) as name:
            run = Path(name)
            label = "qa-cycle01-office"
            WATCH.ensure_run_outputs(run, label, "open")
            (run / (label + ".ready.json")).write_text("keep", encoding="utf-8")
            with self.assertRaisesRegex(WATCH.WatchError, "refusing overwrite"):
                WATCH.ensure_run_outputs(run, label, "open")
            self.assertEqual((run / (label + ".ready.json")).read_text(encoding="utf-8"), "keep")

    def test_close_requires_existing_start_ready_and_open_receipt(self):
        with tempfile.TemporaryDirectory(prefix="watch-run-", dir=WATCH.TMP) as name:
            run = Path(name)
            label = "qa-cycle01-office"
            with self.assertRaisesRegex(WATCH.WatchError, "required prior evidence missing"):
                WATCH.ensure_run_outputs(run, label, "close")
            for suffix in (".start.json", ".ready.json", "-open.receipt.json"):
                (run / (label + suffix)).write_text("{}", encoding="utf-8")
            WATCH.ensure_run_outputs(run, label, "close")

    def test_original_first_frame_budgets_remain_15_and_60_seconds(self):
        class Recorder:
            duration = 15_000

            @staticmethod
            def duration_ms(_start, _end):
                return Recorder.duration

        start = {"observedAt": "2026-11-03T00:00:00Z"}
        ready = {"observedAt": "2026-11-03T00:00:15Z"}
        WATCH.ensure_ready_budget(Recorder(), start, ready, 15)
        Recorder.duration = 15_001
        with self.assertRaisesRegex(WATCH.WatchError, "original 15s budget"):
            WATCH.ensure_ready_budget(Recorder(), start, ready, 15)
        Recorder.duration = 60_000
        ready = {"observedAt": "2026-11-03T00:01:00Z"}
        WATCH.ensure_ready_budget(Recorder(), start, ready, 60)
        Recorder.duration = 60_001
        with self.assertRaisesRegex(WATCH.WatchError, "original 60s budget"):
            WATCH.ensure_ready_budget(Recorder(), start, ready, 60)
        self.assertEqual(WATCH.output_names("qa-cycle01-office"), (
            "qa-cycle01-office-start.receipt.json", "qa-cycle01-office.start.json",
            "qa-cycle01-office-open.receipt.json", "qa-cycle01-office.ready.json",
            "qa-cycle01-office-close-start.receipt.json", "qa-cycle01-office.close-start.json",
            "qa-cycle01-office-closed.receipt.json", "qa-cycle01-office.closed.json",
            "qa-cycle01-office.result.json"))

    def test_close_deadline_and_post_close_sample_remain_distinct(self):
        open_stage = ast.parse(inspect.getsource(WATCH.open_stage)).body[0]
        close_stage = ast.parse(inspect.getsource(WATCH.close_stage)).body[0]
        open_budget = next(node for node in ast.walk(open_stage)
                           if isinstance(node, ast.Assign)
                           and any(isinstance(target, ast.Name) and target.id == "budget"
                                   for target in node.targets))
        self.assertEqual(ast.dump(open_budget.value, include_attributes=False),
                         "IfExp(test=Compare(left=Attribute(value=Name(id='args', ctx=Load()), "
                         "attr='kind', ctx=Load()), ops=[Eq()], comparators=[Constant(value='html')]), "
                         "body=Constant(value=60), orelse=Constant(value=15))")
        deadline = next(node for node in ast.walk(close_stage)
                        if isinstance(node, ast.Assign)
                        and any(isinstance(target, ast.Name) and target.id == "deadline"
                                for target in node.targets))
        self.assertIsInstance(deadline.value, ast.BinOp)
        self.assertIsInstance(deadline.value.left, ast.Call)
        self.assertIsInstance(deadline.value.left.func, ast.Attribute)
        self.assertEqual(deadline.value.left.func.attr, "timestamp")
        self.assertIsInstance(deadline.value.right, ast.Constant)
        self.assertEqual(deadline.value.right.value, 5)
        self.assertTrue(any(isinstance(node, ast.Call) and isinstance(node.func, ast.Name)
                            and node.func.id == "stable_close_sample"
                            for node in ast.walk(close_stage)))
        self.assertTrue(any(isinstance(node, ast.Attribute) and node.attr == "sample_timeout_seconds"
                            for node in ast.walk(close_stage)))
