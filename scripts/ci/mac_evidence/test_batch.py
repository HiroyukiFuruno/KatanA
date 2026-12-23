"""処理中の Cargo 出力と後続の掃除との境界を確認する。"""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from execute import BATCHES, batch_steps
from cargo_target_lease import LeaseBusy, target_lease
from plan import steps


class BatchLifetime(unittest.TestCase):
    def test_exclusive_cleanup_waits_for_workspace_and_harness(self):
        with TemporaryDirectory() as tmp:
            work = Path(tmp).resolve()
            target = work / "target"
            with batch_steps(work, BATCHES[0]) as commands:
                self.assertEqual(commands, steps()[:-2])
                self.assertIn("harness", dict(commands))
                with target_lease(target, exclusive=False, nonblocking=True):
                    pass
                with self.assertRaises(LeaseBusy):
                    with target_lease(target, exclusive=True, nonblocking=True):
                        self.fail("cleanup entered during verification")
                with target_lease(work / "other", exclusive=True, nonblocking=True):
                    pass
            with target_lease(target, exclusive=True, nonblocking=True):
                pass

    def test_failed_batch_releases_target_and_coverage_keeps_own_lifetime(self):
        with TemporaryDirectory() as tmp:
            work = Path(tmp).resolve()
            with self.assertRaises(SystemExit):
                with batch_steps(work, BATCHES[0]):
                    raise SystemExit(101)
            with batch_steps(work, BATCHES[1]) as commands:
                self.assertEqual(commands, steps()[-2:])
                with target_lease(work / "target", exclusive=True, nonblocking=True):
                    pass
