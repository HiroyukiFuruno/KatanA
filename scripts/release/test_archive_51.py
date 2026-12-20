"""公開版との差分が OpenSpec の保管だけであることを検査する。"""

from contextlib import chdir
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

RELEASE = Path(__file__).resolve().parent
sys.path.insert(0, str(RELEASE))
from archive_51 import BRANCH, CHANGE, CHANGES, SPEC, VERSION, verify_scope


class ArchiveScope(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.enterContext(chdir(temp.name))
        self.git("init", "-q")
        self.active = CHANGES / CHANGE
        self.active.mkdir(parents=True)
        (self.active / "tasks.md").write_text("- [ ] 4.9 verify\n")
        (self.active / "design.md").write_text("original")
        self.commit()
        self.archive = CHANGES / "archive" / f"2026-12-20-{CHANGE}"
        self.archive.parent.mkdir()
        self.active.rename(self.archive)
        SPEC.parent.mkdir(parents=True)
        SPEC.write_text("synced")
        (self.archive / "tasks.md").write_text("- [x] 4.9 verify\n")
        self.commit()

    def git(self, *args):
        subprocess.run(["git", *args], check=True, timeout=20)

    def commit(self):
        self.git("add", ".")
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

    def test_records_only(self):
        self.assertEqual(verify_scope("HEAD~1"), self.archive / "tasks.md")
        Path("app.rs").write_text("fn main() {}")
        self.commit()
        with self.assertRaises(ValueError):
            verify_scope("HEAD~2")

    def test_duplicate_or_changed_record(self):
        self.active.mkdir()
        with self.assertRaises(ValueError):
            verify_scope("HEAD~1")
        self.active.rmdir()
        (self.archive / "design.md").write_text("changed")
        self.commit()
        with self.assertRaises(ValueError):
            verify_scope("HEAD~2")

    def test_exact_branch(self):
        def mode(branch, version=VERSION):
            return subprocess.check_output([
                "bash", str(RELEASE / "select-pr-readiness-mode.sh"),
                branch, version, "pr-bootstrap",
            ], text=True, timeout=20).strip()
        self.assertEqual(mode(BRANCH), "post-release-evidence")
        self.assertEqual(mode(BRANCH + "-other"), "pr-bootstrap")
        self.assertEqual(mode(BRANCH, "0.22.52"), "pr-bootstrap")
        self.active.mkdir()
        with self.assertRaises(subprocess.CalledProcessError):
            mode(BRANCH)
