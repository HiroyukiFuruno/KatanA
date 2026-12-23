"""作業中、コミット、マージ後で実際に公開する版を判定する。"""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "check_file_length.py"


class ImplementationLines(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.repo = Path(scratch.name)
        local = subprocess.check_output(["git", "rev-parse", "--local-env-vars"], text=True)
        self.env = {k: v for k, v in os.environ.items() if k not in local.splitlines()}
        self.git("init", "-q")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "commit.gpgSign", "false")
        self.git("commit", "--allow-empty", "-qm", "base")

    def git(self, *args):
        return subprocess.check_output(["git", *args], env=self.env, cwd=self.repo, text=True)

    def check(self, mode, *failed):
        result = subprocess.run([sys.executable, "-B", str(SCRIPT), mode], env=self.env,
                                cwd=self.repo, capture_output=True, text=True)
        self.assertEqual(result.returncode, int(bool(failed)), result.stderr)
        self.assertCountEqual(result.stderr.splitlines(), [f"{name}: 201 > 200" for name in failed])

    def write_lines(self, names, count):
        for name in names:
            (self.repo / name).write_bytes(b"line\n" * (count - 1) + b"last")

    def test_untracked_and_final_line_without_newline(self):
        names = ("Dockerfile", "ui.Dockerfile", "Dockerfile.test", "tools.just", "setup.ps1",
                 "view.m", "shader.wgsl", "main.wxs", "test.py", "logic.rs", "space name.sh")
        self.write_lines(names, 200)
        self.check("--all")
        self.write_lines(names, 201)
        self.check("--worktree", *names)
        self.check("--all", *names)
        self.check("--staged")

    def test_index_and_committed_bytes_are_distinct_from_local_edits(self):
        names = ("source.rs",)
        self.write_lines(names, 201)
        self.git("add", "--", *names)
        self.write_lines(names, 200)
        self.check("--staged", *names)
        self.check("--worktree")
        self.git("commit", "-qm", "over limit")
        self.check("HEAD^", *names)
        self.git("add", "--", *names)
        (self.repo / names[0]).write_bytes(b"changed\n" * 201)
        self.check("--worktree", *names)
        self.check("--staged")


if __name__ == "__main__":
    unittest.main()
