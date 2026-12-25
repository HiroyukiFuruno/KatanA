"""外部同期の単体契約。"""

import json
import unittest

from registry_sync_fixture import RegistrySyncFixture, SECRET


class SyncExternalTests(RegistrySyncFixture):
    def test_existing_or_uncertain_version_never_submits(self):
        for mode, status, reason in (
            ("published", "skipped", "already_published"),
            ("pending", "skipped", "submission_pending"),
            ("partial", "failed", "submission_state_unknown"),
            ("unavailable", "failed", "submission_state_unknown"),
        ):
            with self.subTest(mode=mode):
                self.command_log.write_text("")
                result = self._run(komac_mode=mode)
                self.assertEqual(result.returncode, 0)
                target = self._targets(self._result())["winget"]
                self.assertEqual((target["status"], target["reason"]), (status, reason))
                self.assertEqual([json.loads(row)[0] for row in self.command_log.read_text().splitlines()], ["list"])
                self._assert_secret_not_logged(result.stdout + result.stderr)

    def test_fork_state_does_not_imply_a_permission_failure(self):
        for mode, expected in (("behind", "behind"), ("success", "synchronized"), ("unknown-fork", "unknown")):
            with self.subTest(mode=mode):
                result = self._run(komac_mode=mode)
                self.assertEqual(result.returncode, 0)
                target = self._targets(self._result())["winget"]
                self.assertEqual(target["fork_status"], expected)
                self.assertEqual(target["reason"], "submission_completed")
                self._assert_secret_not_logged(result.stdout + result.stderr)

    def test_unconfigured_targets_are_recorded_as_skipped(self) -> None:
        result = self._run(configured=False)

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        targets = self._targets(self._result())
        self.assertEqual(set(targets), {"homebrew", "linuxbrew", "winget"})
        self.assertTrue(all(target["status"] == "skipped" for target in targets.values()))
        self.assertIn("| homebrew | skipped | token_not_configured |", self.summary.read_text())
        self.assertNotIn("all", result.stdout.decode().lower())

    def test_configured_targets_succeed_and_preserve_winget_arguments(self) -> None:
        result = self._run()

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        targets = self._targets(self._result())
        self.assertTrue(all(target["status"] == "success" for target in targets.values()))
        calls = [json.loads(line) for line in self.command_log.read_text().splitlines()]
        self.assertEqual([call[0] for call in calls], ["list", "update"])
        self.assertIn("HiroyukiFuruno.katana-desktop", calls[0])
        self.assertIn("https://github.com/yukiyukiyukihiro/KatanA/releases/download/v0.22.43/KatanA-windows-x86_64.msi", calls[1])
        self.assertIn("https://github.com/yukiyukiyukihiro/KatanA/releases/tag/v0.22.43", calls[1])
        self.assertIn("--submit", calls[1])
        self.assertEqual(targets["winget"]["reason"], "submission_completed")
        self.assertIn("WinGet: submission completed", result.stdout.decode())
        self.assertNotIn("WinGet: synchronized", result.stdout.decode())
        self._assert_secret_not_logged(result.stdout + result.stderr)

    def test_homebrew_failure_is_recorded_and_other_targets_continue(self) -> None:
        result = self._run(homebrew_status="9")

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        targets = self._targets(self._result())
        self.assertEqual(targets["homebrew"]["status"], "failed")
        self.assertEqual(targets["homebrew"]["reason"], "updater_failed")
        self.assertEqual(targets["linuxbrew"]["status"], "success")
        self.assertEqual(targets["winget"]["status"], "success")
        summary = self.summary.read_text()
        self.assertIn("| homebrew | failed | updater_failed |", summary)
        self.assertIn("| linuxbrew | success | updated |", summary)
        self.assertIn("| winget | success | submission_completed |", summary)
        self.assertIn("::warning title=External registry sync failed::", result.stdout.decode())
        self.assertEqual([json.loads(line)[0] for line in self.command_log.read_text().splitlines()], ["list", "update"])

    def test_komac_unavailable_after_install_attempt_is_failed(self) -> None:
        result = self._run(komac_available=False)

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        winget = self._targets(self._result())["winget"]
        self.assertEqual(winget["status"], "failed")
        self.assertEqual(winget["reason"], "komac_unavailable")
        self.assertIn("| winget | failed | komac_unavailable |", self.summary.read_text())
        self.assertIn("::warning title=WinGet同期失敗::", result.stdout.decode())

    def test_winget_lookup_error_is_failed_not_reported_as_missing_package(self) -> None:
        result = self._run(komac_mode="lookup-failure")

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        targets = self._targets(self._result())
        self.assertEqual(targets["winget"]["status"], "failed")
        self.assertEqual(targets["winget"]["reason"], "package_lookup_failed")
        summary = self.summary.read_text()
        self.assertIn("| winget | failed | package_lookup_failed |", summary)
        self.assertIn("::warning title=WinGet同期失敗::", result.stdout.decode())
        self._assert_secret_not_logged(result.stdout + result.stderr)

    def test_create_ref_permission_error_is_failed_and_warned_without_secret(self) -> None:
        result = self._run(komac_mode="create-ref-failure")

        self.assertEqual(result.returncode, 0, result.stderr.decode())
        targets = self._targets(self._result())
        self.assertEqual(targets["winget"]["status"], "failed")
        self.assertEqual(targets["winget"]["reason"], "create_ref_permission_denied")
        self.assertEqual(targets["winget"]["fork_status"], "behind")
        self.assertIn("/issues/1142", targets["winget"]["guidance"])
        summary = self.summary.read_text()
        self.assertIn("| winget | failed | Check WinGet fork synchronization and credential access", summary)
        self.assertIn("Komac issue #1142", summary)
        self.assertIn("::warning title=WinGet同期失敗::", result.stdout.decode())
        self.assertIn("1 failed target(s); product release is not blocked", result.stdout.decode())
        self._assert_secret_not_logged(result.stdout + result.stderr)

    def _assert_secret_not_logged(self, output: bytes) -> None:
        result_json = (self.artifacts / "external-registry-sync.json").read_bytes()
        summary = self.summary.read_bytes()
        calls = self.command_log.read_bytes()
        self.assertNotIn(SECRET.encode(), output)
        self.assertNotIn(SECRET.encode(), result_json)
        self.assertNotIn(SECRET.encode(), summary)
        self.assertNotIn(SECRET.encode(), calls)


if __name__ == "__main__":
    unittest.main()
