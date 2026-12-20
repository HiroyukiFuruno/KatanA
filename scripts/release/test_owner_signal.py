"""実際の検証プロセスが終了するまで target の使用権を保護する。"""

import os
from pathlib import Path
import signal
import subprocess
import sys
import time

from test_owner_verification import OwnerFixture
from cargo_target_lease import LeaseBusy, target_lease


class OwnerSignalTests(OwnerFixture):
    def test_owner_signal_keeps_lease_until_real_check_child_exits(self):
        if os.name != "posix":
            self.skipTest("process-group signal forwarding is validated on POSIX")
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "owner-signal-lease-fixture"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "owner-signal-lease-fixture"\nversion = "0.1.0"\n',
            encoding="utf-8",
        )
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")

        for label, owner_signal in (("term", signal.SIGTERM), ("interrupt", signal.SIGINT),
                                    ("kill", signal.SIGKILL)):
            with self.subTest(label=label):
                ready = self.root / f"{label}-ready"
                received = self.root / f"{label}-received"
                release = self.root / f"{label}-release"
                finished = self.root / f"{label}-finished"
                child = self.root / f"{label}-check-child.py"
                leader = self.root / f"{label}-check-leader.py"
                child.write_text(
                    "import os, signal, time\n"
                    "from pathlib import Path\n"
                    f"ready=Path({str(ready)!r}); received=Path({str(received)!r}); "
                    f"release=Path({str(release)!r}); finished=Path({str(finished)!r})\n"
                    "def hold(signum, _frame):\n"
                    " received.write_text(str(signum))\n"
                    " while not release.exists(): time.sleep(0.01)\n"
                    "signal.signal(signal.SIGTERM, hold)\n"
                    "signal.signal(signal.SIGINT, hold)\n"
                    "ready.write_text(str(os.getpid()))\n"
                    "while not release.exists(): time.sleep(0.01)\n"
                    "finished.write_text('done')\n",
                    encoding="utf-8",
                )
                leader.write_text(
                    "import subprocess, sys\n"
                    f"raise SystemExit(subprocess.run([sys.executable, {str(child)!r}], "
                    "close_fds=True).returncode)\n",
                    encoding="utf-8",
                )
                owner_script = self.root / f"{label}-owner.py"
                owner_script.write_text(
                    "import sys\n"
                    f"sys.path.insert(0, {str(Path(__file__).resolve().parent)!r})\n"
                    f"sys.path.insert(0, {str(Path(__file__).resolve().parents[1] / 'ci')!r})\n"
                    "from pathlib import Path\n"
                    "import owner_verification as owner\n"
                    f"owner.COMMAND = [sys.executable, {str(leader)!r}]\n"
                    "raise SystemExit(owner.run_owned_check(Path.cwd()))\n",
                    encoding="utf-8",
                )
                environment = self.environment | {"CARGO_TARGET_DIR": str(self.root / "target")}
                owner_process = subprocess.Popen(
                    [sys.executable, str(owner_script)], cwd=self.root, env=environment,
                    start_new_session=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                    text=True,
                )
                try:
                    self.wait_for_path(ready, owner_process)
                    if owner_signal != signal.SIGKILL:
                        owner_process.send_signal(owner_signal)
                        self.wait_for_path(received, owner_process)
                    else:
                        owner_process.kill()
                        owner_process.wait(timeout=10)
                        self.assertEqual(-signal.SIGKILL, owner_process.returncode)

                    with self.assertRaisesRegex(LeaseBusy, "target lease is held"):
                        with target_lease(self.root / "target", exclusive=True,
                                          nonblocking=True):
                            self.fail("live check child must retain its target lease")

                    release.touch()
                    if owner_signal != signal.SIGKILL:
                        output, _ = owner_process.communicate(timeout=15)
                        self.assertEqual(128 + owner_signal, owner_process.returncode, output)
                    self.wait_for_lease_release(self.root / "target")
                    self.assertTrue(finished.is_file())
                    if owner_signal == signal.SIGKILL:
                        output, _ = owner_process.communicate(timeout=10)
                        self.assertEqual(-signal.SIGKILL, owner_process.returncode, output)
                finally:
                    release.touch()
                    if owner_process.poll() is None:
                        owner_process.kill()
                    if owner_process.stdout and not owner_process.stdout.closed:
                        owner_process.communicate(timeout=10)

    def wait_for_path(self, marker: Path, process: subprocess.Popen, timeout: float = 30):
        deadline = time.monotonic() + timeout
        while not marker.exists():
            if process.poll() is not None:
                output, _ = process.communicate()
                self.fail(f"process exited before {marker.name}: {process.returncode} {output}")
            if time.monotonic() >= deadline:
                self.fail(f"timed out waiting for {marker.name}")
            time.sleep(0.01)

    def wait_for_lease_release(self, target: Path):
        deadline = time.monotonic() + 30
        while True:
            try:
                with target_lease(target, exclusive=True, nonblocking=True):
                    return
            except LeaseBusy:
                if time.monotonic() >= deadline:
                    self.fail("check process exited without releasing its target lease")
                time.sleep(0.01)
