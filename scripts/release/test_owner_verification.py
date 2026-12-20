"""Real Git/Just process tests for receipt binding, not production quality results."""

import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest

from cargo_fixture_environment import fixture_environment
from owner_verification import RECEIPT_NAME, VerificationSession
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ci"))
from cargo_target_lease import target_lease

RUNNER = Path(__file__).resolve().parent / "run-owned-push-check.py"


class OwnerFixture(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name).resolve()
        self.environment = fixture_environment(self.root, os.environ)
        subprocess.run(["git", "init", "-q", str(self.root)], check=True, env=self.environment)

    def tearDown(self):
        self.temporary.cleanup()

    def fixture(self, recipe: str):
        (self.root / "Justfile").write_text("check-push:\n    " + recipe + "\n")
        (self.root / "tracked.txt").write_text("unchanged\n")
        subprocess.run(["git", "add", "Justfile", "tracked.txt"], cwd=self.root, check=True, env=self.environment)
        subprocess.run(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"],
                       cwd=self.root, check=True, env=self.environment)
        return subprocess.run(["git", "rev-parse", "HEAD"], cwd=self.root, check=True,
                              capture_output=True, text=True, env=self.environment).stdout.strip()

    def run_owner(self, session):
        environment = session.environment()
        environment = fixture_environment(self.root, environment)
        return subprocess.run([sys.executable, str(RUNNER)], cwd=self.root, env=environment,
                              check=False, capture_output=True, text=True)


class OwnerVerificationTests(OwnerFixture):
    def test_parent_output_paths_do_not_enter_fixtures(self):
        parent = {
            "CARGO_BUILD_TARGET_DIR": "outside", "CARGO_TARGET_DIR": "outside",
            "CARGO_BUILD_BUILD_DIR": "outside", "CARGO_LLVM_COV_TARGET_DIR": "outside",
            "CARGO_LLVM_COV_BUILD_DIR": "outside", "LLVM_PROFILE_FILE": "outside",
            "CARGO_HOME": "registry",
        }
        self.assertEqual(fixture_environment(self.root, parent), {
            "CARGO_TARGET_DIR": str(self.root / "target"), "CARGO_HOME": "registry",
        })
        self.assertEqual(parent["CARGO_TARGET_DIR"], "outside")

    def test_fixed_owner_command_issues_one_matching_receipt(self):
        revision = self.fixture("printf 'fixed check executed\\n'")
        with VerificationSession(self.root, revision) as session:
            result = self.run_owner(session)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("fixed check executed", result.stdout)
            self.assertEqual(session.verified_source(), revision)
            second = self.run_owner(session)
            self.assertEqual(second.returncode, 2)

    def test_skipped_and_failed_command_never_provide_a_receipt(self):
        revision = self.fixture("exit 7")
        with VerificationSession(self.root, revision) as session:
            self.assertIsNone(session.verified_source())
            result = self.run_owner(session)
            self.assertNotEqual(result.returncode, 0)
            self.assertIsNone(session.verified_source())

    def test_source_changes_during_owner_check_are_rejected(self):
        revision = self.fixture("printf changed >> tracked.txt")
        with VerificationSession(self.root, revision) as session:
            result = self.run_owner(session)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn("clean tracked source", result.stderr)
            self.assertIsNone(session.verified_source())

    def test_another_session_receipt_cannot_be_reused(self):
        revision = self.fixture("printf checked")
        with VerificationSession(self.root, revision) as first, VerificationSession(self.root, revision) as second:
            self.assertEqual(self.run_owner(first).returncode, 0)
            (second.directory / RECEIPT_NAME).write_bytes((first.directory / RECEIPT_NAME).read_bytes())
            with self.assertRaisesRegex(ValueError, "does not match"):
                second.verified_source()

    def test_author_exit_zero_without_owner_token_is_rejected(self):
        revision = self.fixture("printf checked")
        with VerificationSession(self.root, revision) as session:
            (session.directory / RECEIPT_NAME).write_text(json.dumps({"source": revision, "exitCode": 0}))
            with self.assertRaisesRegex(ValueError, "does not match"):
                session.verified_source()

    def test_cargo_owner_check_holds_shared_target_lease(self):
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "owner-lease-fixture"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "owner-lease-fixture"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
        probe = self.root / "lease_probe.py"
        probe.write_text(
            "import sys\n"
            f"sys.path.insert(0, {str(Path(__file__).resolve().parents[1] / 'ci')!r})\n"
            "from pathlib import Path\n"
            "from cargo_target_lease import LeaseBusy, target_lease\n"
            "try:\n"
            "    with target_lease(Path('target'), exclusive=True, nonblocking=True):\n"
            "        raise SystemExit('owner check did not hold a shared target lease')\n"
            "except LeaseBusy:\n"
            "    print('owner lease held')\n",
            encoding="utf-8",
        )
        revision = self.fixture(f"{shlex.quote(sys.executable)} {shlex.quote(str(probe))}")
        with VerificationSession(self.root, revision) as session:
            result = self.run_owner(session)
            self.assertEqual(0, result.returncode, result.stdout + result.stderr)
            self.assertIn("owner lease held", result.stdout)
            self.assertEqual(revision, session.verified_source())

    def test_owner_check_refuses_while_cleanup_lease_is_active(self):
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "owner-cleanup-lease-fixture"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "owner-cleanup-lease-fixture"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
        marker = self.root / "check-started"
        revision = self.fixture(f"touch {shlex.quote(str(marker))}")
        with VerificationSession(self.root, revision) as session:
            with target_lease(self.root / "target", exclusive=True, nonblocking=True):
                result = self.run_owner(session)
            self.assertNotEqual(0, result.returncode)
            self.assertIn("target lease is held", result.stderr)
            self.assertFalse(marker.exists())
            self.assertIsNone(session.verified_source())

    def test_failed_cargo_owner_check_releases_shared_lease(self):
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "owner-failure-lease-fixture"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "owner-failure-lease-fixture"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
        revision = self.fixture("exit 7")
        with VerificationSession(self.root, revision) as session:
            result = self.run_owner(session)
            self.assertNotEqual(0, result.returncode)
            with target_lease(self.root / "target", exclusive=True, nonblocking=True):
                pass

if __name__ == "__main__":
    unittest.main()
