"""出力先の識別、ロックの配置、実行環境間の排他を検証する。"""

import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import cargo_target_lease as lease
from cargo_target_lease import _validate_directory_chain

CI = Path(__file__).resolve().parent


class CargoLeaseIdentityTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="katana-lease-identity-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.target = self.root / "target"
        self.runtime = lease.lease_path(self.target).parent

    def test_distinct_targets_are_independent_and_bad_lock_refuses(self):
        with lease.target_lease(self.target, exclusive=False, runtime_directory=self.runtime):
            other = self.root / "other-target"
            code = (
                "import sys\n"
                f"sys.path.insert(0, {str(CI)!r})\n"
                "from pathlib import Path\n"
                "from cargo_target_lease import target_lease\n"
                f"with target_lease(Path({str(other)!r}), exclusive=True, nonblocking=True, runtime_directory=Path({str(self.runtime)!r})):\n"
                " pass\n"
            )
            result = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True)
            self.assertEqual(0, result.returncode, result.stdout + result.stderr)

        malformed_runtime = self.root / "malformed-runtime"
        malformed_runtime.mkdir(mode=0o700)
        lock = lease.lease_path(self.target, malformed_runtime)
        outside = self.root / "outside-lock"
        outside.write_text("untouched")
        lock.symlink_to(outside)
        with self.assertRaises(lease.LeaseUnavailable):
            with lease.target_lease(self.target, exclusive=True,
                                    runtime_directory=malformed_runtime):
                self.fail("symlink lock must not be accepted")
        self.assertEqual("untouched", outside.read_text())

        nonregular_runtime = self.root / "nonregular-runtime"
        nonregular_runtime.mkdir(mode=0o700)
        lease.lease_path(self.target, nonregular_runtime).mkdir()
        with self.assertRaises(lease.LeaseUnavailable):
            with lease.target_lease(self.target, exclusive=True,
                                    runtime_directory=nonregular_runtime):
                self.fail("directory lock must not be accepted")

        if os.name != "nt":
            unsafe_lock_runtime = self.root / "unsafe-lock-runtime"
            unsafe_lock_runtime.mkdir(mode=0o700)
            unsafe_lock = lease.lease_path(self.target, unsafe_lock_runtime)
            unsafe_lock.write_text("", encoding="ascii")
            unsafe_lock.chmod(0o644)
            with self.assertRaisesRegex(lease.LeaseUnavailable, "owner or mode"):
                with lease.target_lease(self.target, exclusive=True,
                                        runtime_directory=unsafe_lock_runtime):
                    self.fail("group-readable lock must not be accepted")

            inside_runtime = self.target / "private-runtime"
            inside_runtime.mkdir(parents=True, mode=0o700)
            with self.assertRaisesRegex(lease.LeaseUnavailable, "outside the Cargo target"):
                lease.lease_path(self.target, inside_runtime)

        if os.name != "nt":
            unsafe_runtime = self.root / "unsafe-runtime"
            unsafe_runtime.mkdir()
            # WHY: 証跡収集時の umask 077 に左右されず、拒否すべき権限を再現する。
            unsafe_runtime.chmod(0o755)
            with self.assertRaisesRegex(lease.LeaseUnavailable, "mode 0700"):
                lease.lease_path(self.target, unsafe_runtime)

    def test_runtime_environment_differences_share_identity(self):
        with lease.target_lease(self.target, exclusive=False):
            alternate_environment = os.environ.copy()
            alternate_environment["XDG_RUNTIME_DIR"] = str(self.root / "alternate-runtime")
            alternate_environment["TMPDIR"] = str(self.root / "alternate-temp")
            code = (
                "import sys\n"
                f"sys.path.insert(0, {str(CI)!r})\n"
                "from pathlib import Path\n"
                "from cargo_target_lease import LeaseBusy, target_lease\n"
                "try:\n"
                f"    with target_lease(Path({str(self.target)!r}), exclusive=True, nonblocking=True):\n"
                "        raise SystemExit('environment changed the lease identity')\n"
                "except LeaseBusy:\n"
                "    print('same lease')\n"
            )
            result = subprocess.run([sys.executable, "-c", code], env=alternate_environment,
                                    capture_output=True, text=True)
            self.assertEqual(0, result.returncode, result.stdout + result.stderr)
            self.assertIn("same lease", result.stdout)

    def test_original_runtime_components_reject_posix_world_writable_and_symlink_paths(self):
        home = self.root / "runtime-home"
        home.mkdir(mode=0o700)
        cache = home / ".cache"
        cache.mkdir(mode=0o700)
        (cache / "katana").mkdir(mode=0o700)
        (cache / "katana/target-leases").mkdir(mode=0o700)
        if os.name != "nt":
            cache.chmod(0o777)
            with self.assertRaisesRegex(lease.LeaseUnavailable, "writable by others"):
                _validate_directory_chain(cache / "katana/target-leases", home)

            cache.chmod(0o700)
        (cache / "katana/target-leases").rmdir()
        (cache / "katana").rmdir()
        private = home / "private-runtime"
        private.mkdir(mode=0o700)
        (private / "target-leases").mkdir(mode=0o700)
        (cache / "katana").symlink_to(private, target_is_directory=True)
        with self.assertRaisesRegex(lease.LeaseUnavailable, "symlink or non-directory"):
            _validate_directory_chain(cache / "katana/target-leases", home)
