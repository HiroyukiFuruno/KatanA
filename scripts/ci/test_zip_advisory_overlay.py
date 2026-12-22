from __future__ import annotations

from zip_advisory_fixtures import unittest, dt, mock, MODULE
from zip_advisory_expiry import ExpiryCases
from zip_advisory_manifest import ManifestCases
from zip_advisory_runner import RunnerCases

class ZipOverlayTests(
    ExpiryCases,
    ManifestCases,
    RunnerCases,
    unittest.TestCase,
):
    def setUp(self):
        # 例外の有効期間中の実行分岐を固定し、期限切れの拒否は別途確認する。
        class BeforeExpiration(dt.datetime):
            @classmethod
            def now(cls, tz=None):
                return cls(2026, 11, 6, tzinfo=tz)
        clock = mock.patch.object(MODULE.dt, "datetime", BeforeExpiration)
        clock.start()
        self.addCleanup(clock.stop)

    def test_expired_cli_refuses_before_subprocess(self):
        with mock.patch.object(MODULE.dt, "datetime") as clock, mock.patch.object(MODULE.subprocess, "run") as command:
            clock.now.return_value.date.return_value = dt.date(2026, 11, 7)
            self.assertEqual(MODULE.run("cargo-deny", None, []), 78)
            command.assert_not_called()



if __name__ == "__main__":
    unittest.main()
