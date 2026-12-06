"""Verify the evidence Python bootstrap creates an isolated venv."""

from __future__ import annotations

import os
from pathlib import Path
import subprocess
import sys
import unittest
import venv


ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / "scripts/release/prepare-evidence-python.sh"
WITH_SCRATCH = ROOT / "scripts/ci/with-scratch.py"
CHILD_FLAG = "KATANA_PREPARE_EVIDENCE_TEST_CHILD"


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

    def run_in_scratch(self, test_name: str) -> None:
        environment = os.environ.copy()
        environment[CHILD_FLAG] = "1"
        result = subprocess.run(
            [
                sys.executable,
                str(WITH_SCRATCH),
                "--",
                sys.executable,
                str(Path(__file__).resolve()),
                test_name,
            ],
            cwd=ROOT,
            env=environment,
            text=True,
            stdout=subprocess.PIPE,
            check=False,
        )
        self.assertEqual(result.returncode, 0)

    def test_shared_python_link_is_replaced_without_removing_existing_files(self) -> None:
        if os.environ.get(CHILD_FLAG) != "1":
            self.run_in_scratch("test_shared_python_link_is_replaced_without_removing_existing_files")
            return

        working_directory = Path(os.environ["KATANA_SCRATCH_DIR"])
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
        if os.environ.get(CHILD_FLAG) != "1":
            self.run_in_scratch("test_existing_valid_venv_is_reused")
            return

        working_directory = Path(os.environ["KATANA_SCRATCH_DIR"])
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
    if os.environ.get(CHILD_FLAG) == "1":
        unittest.main(argv=[sys.argv[0], f"PrepareEvidencePythonTests.{sys.argv[1]}"], exit=True)
    unittest.main()
