"""Process-level tests for target cleanup leases and managed Cargo checks."""

from __future__ import annotations

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest

import cargo_target_lease as lease
import cargo_sweep_guard

ROOT = Path(__file__).resolve().parents[2]
CI = ROOT / "scripts/ci"
CLEAN = CI / "cargo_clean_guard.py"
SWEEP = CI / "cargo_sweep_guard.py"


class CargoTargetLeaseProcessTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="katana-target-lease-")
        self.root = Path(self.temporary.name)
        self.manifest = self.make_crate()
        self.target = self.root / "target"
        self.runtime = lease.lease_path(self.target).parent
        self.environment = os.environ.copy()
        self.environment.update(
            CARGO_TARGET_DIR=str(self.target),
            CARGO_BUILD_BUILD_DIR=str(self.target),
            CARGO_NET_OFFLINE="true",
        )

    def tearDown(self):
        self.temporary.cleanup()

    def test_running_test_holds_next_binary_against_clean_and_sweep(self):
        self.environment["LEASE_TEST_BARRIER"] = str(self.root / "barrier")
        self.environment["LEASE_TEST_SECOND"] = str(self.root / "second-ran")
        runner = self.root / "run-managed-cargo-test.py"
        runner.write_text(
            "import os, subprocess, sys\n"
            f"sys.path.insert(0, {str(CI)!r})\n"
            "from pathlib import Path\n"
            "from cargo_target_lease import target_lease\n"
            "target = Path(os.environ['CARGO_TARGET_DIR'])\n"
            "command = ['cargo', 'test', '--manifest-path', "
            f"{str(self.manifest)!r}, '--test', 'a_first', '--test', 'b_second', "
            "'--message-format=json', '--', '--test-threads=1']\n"
            "with target_lease(target, exclusive=False):\n"
            "    raise SystemExit(subprocess.run(command, env=os.environ.copy()).returncode)\n",
            encoding="utf-8",
        )
        output_path = self.root / "cargo-test-output.jsonl"
        with output_path.open("w", encoding="utf-8") as output:
            process = subprocess.Popen(
                [sys.executable, str(runner)], env=self.environment,
                stdout=output, stderr=subprocess.STDOUT,
            )
        try:
            self.wait_for(self.root / "barrier", process)
            messages = (json.loads(line) for line in output_path.read_text(encoding="utf-8").splitlines()
                        if line.startswith("{"))
            next_binaries = [Path(message["executable"]) for message in messages
                             if message.get("reason") == "compiler-artifact"
                             and message["target"]["name"] == "b_second" and message.get("executable")]
            self.assertEqual(1, len(next_binaries), "Cargo should report the next test executable")
            next_binary = next_binaries[0]
            self.assertTrue(next_binary.resolve().is_relative_to(self.target.resolve()))
            self.assertTrue(next_binary.is_file())

            clean = self.run_guard(CLEAN)
            self.assertEqual(75, clean.returncode, clean.stdout + clean.stderr)
            sweep = self.run_guard(SWEEP, "--dry-run")
            self.assertEqual(0, sweep.returncode, sweep.stdout + sweep.stderr)
            self.assertIn("Cargo sweep skipped safely", sweep.stdout)
            self.assertTrue(next_binary.is_file())

            (self.root / "release").touch()
            process.wait(timeout=60)
            output = output_path.read_text(encoding="utf-8")
            self.assertEqual(0, process.returncode, output)
            self.assertTrue((self.root / "second-ran").is_file(), output)

            idle_sweep = self.run_guard(SWEEP, "--dry-run")
            self.assertEqual(0, idle_sweep.returncode, idle_sweep.stdout + idle_sweep.stderr)
            if cargo_sweep_guard.fcntl is None or os.name != "posix":
                self.assertIn("Cargo sweep skipped safely", idle_sweep.stdout)
            else:
                self.assertIn("Running cargo-sweep", idle_sweep.stdout)
            self.write_cachedir_tag()
            idle_clean = self.run_guard(CLEAN)
            if cargo_sweep_guard.fcntl is None or os.name != "posix":
                self.assertEqual(75, idle_clean.returncode, idle_clean.stdout + idle_clean.stderr)
                self.assertTrue(self.target.exists())
            else:
                self.assertEqual(0, idle_clean.returncode, idle_clean.stdout + idle_clean.stderr)
                self.assertFalse(self.target.exists())
        finally:
            if process.poll() is None:
                (self.root / "release").touch()
                try:
                    process.communicate(timeout=15)
                except subprocess.TimeoutExpired:
                    process.terminate()
                    process.communicate(timeout=15)
                    raise

    def test_failed_or_interrupted_holder_releases_lease(self):
        for exit_code, interrupt in ((23, False), (0, True)):
            with self.subTest(exit_code=exit_code, interrupt=interrupt):
                marker = self.root / f"holder-{exit_code}-{interrupt}"
                code = (
                    "import sys,time\n"
                    f"sys.path.insert(0, {str(CI)!r})\n"
                    "from pathlib import Path\n"
                    "from cargo_target_lease import target_lease\n"
                    f"with target_lease(Path({str(self.target)!r}), exclusive=False, runtime_directory=Path({str(self.runtime)!r})):\n"
                    f" Path({str(marker)!r}).write_text('ready')\n"
                    + (" while True: time.sleep(0.05)\n" if interrupt else " raise SystemExit(23)\n")
                )
                holder = subprocess.Popen([sys.executable, "-c", code])
                self.wait_for(marker, holder)
                if interrupt:
                    holder.send_signal(signal.SIGTERM)
                    holder.wait(timeout=10)
                else:
                    self.assertEqual(23, holder.wait(timeout=10))
                with lease.target_lease(self.target, exclusive=True, nonblocking=True,
                                        runtime_directory=self.runtime):
                    pass

    def make_crate(self) -> Path:
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "lease-fixture"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "lease-fixture"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        tests = self.root / "tests"
        tests.mkdir()
        (tests / "a_first.rs").write_text(
            "use std::{env, fs, thread, time::Duration};\n"
            "#[test] fn waits_for_release() {\n"
            " let barrier = env::var(\"LEASE_TEST_BARRIER\").unwrap();\n"
            " fs::write(&barrier, \"entered\").unwrap();\n"
            " let release = std::path::PathBuf::from(&barrier).with_file_name(\"release\");\n"
            " while !release.exists() { assert!(std::path::Path::new(&barrier).exists()); thread::sleep(Duration::from_millis(10)); }\n"
            "}\n",
            encoding="utf-8",
        )
        (tests / "b_second.rs").write_text(
            "use std::{env, fs};\n"
            "#[test] fn next_binary_runs() { fs::write(env::var(\"LEASE_TEST_SECOND\").unwrap(), \"ran\").unwrap(); }\n",
            encoding="utf-8",
        )
        return self.root / "Cargo.toml"

    def run_guard(self, script: Path, *arguments: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(script), "--manifest-path", str(self.manifest), *arguments],
            env=self.environment, capture_output=True, text=True, timeout=60,
        )

    def write_cachedir_tag(self) -> None:
        self.target.mkdir(exist_ok=True)
        (self.target / "CACHEDIR.TAG").write_text(
            "Signature: 8a477f597d28d172789f06886806bc55\n", encoding="ascii"
        )

    def wait_for(self, marker: Path, process: subprocess.Popen) -> None:
        deadline = time.monotonic() + 60
        while not marker.exists():
            if process.poll() is not None:
                output, _ = process.communicate()
                self.fail(f"process exited before barrier ({process.returncode}): {output}")
            if time.monotonic() >= deadline:
                self.fail("process did not reach barrier")
            time.sleep(0.01)


if __name__ == "__main__":
    unittest.main()
