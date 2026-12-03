"""Verify the evidence Python bootstrap creates an isolated venv."""

from __future__ import annotations

import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import venv


ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / "scripts/release/prepare-evidence-python.sh"


class PrepareEvidencePythonTests(unittest.TestCase):
    def run_helper(self, working_directory: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["bash", str(HELPER)],
            cwd=working_directory,
            env=os.environ.copy(),
            text=True,
            capture_output=True,
            check=False,
        )

    def test_shared_python_link_is_replaced_without_removing_existing_files(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            working_directory = Path(directory)
            environment = working_directory / "tmp/release-evidence-python"
            (environment / "bin").mkdir(parents=True)
            (environment / "bin/python").symlink_to(sys.executable)
            sentinel = environment / "keep-me.txt"
            sentinel.write_text("preserve", encoding="utf-8")
            requirements = working_directory / "scripts/release/evidence-requirements.txt"
            requirements.parent.mkdir(parents=True)
            requirements.write_text("", encoding="utf-8")

            result = self.run_helper(working_directory)

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((environment / "pyvenv.cfg").is_file())
            self.assertEqual(sentinel.read_text(encoding="utf-8"), "preserve")
            prefix = subprocess.check_output(
                [str(environment / "bin/python"), "-c", "import sys; print(sys.prefix != sys.base_prefix)"],
                text=True,
            ).strip()
            self.assertEqual(prefix, "True")

    def test_existing_valid_venv_is_reused(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            working_directory = Path(directory)
            environment = working_directory / "tmp/release-evidence-python"
            venv.EnvBuilder(with_pip=True).create(environment)
            config = environment / "pyvenv.cfg"
            config_mtime = config.stat().st_mtime_ns
            sentinel = environment / "keep-me.txt"
            sentinel.write_text("preserve", encoding="utf-8")
            requirements = working_directory / "scripts/release/evidence-requirements.txt"
            requirements.parent.mkdir(parents=True)
            requirements.write_text("", encoding="utf-8")

            result = self.run_helper(working_directory)

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(sentinel.read_text(encoding="utf-8"), "preserve")
            self.assertEqual(config.stat().st_mtime_ns, config_mtime)

if __name__ == "__main__":
    unittest.main()
