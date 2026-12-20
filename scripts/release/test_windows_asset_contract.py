"""Windows 配布 ZIP を unzip のない環境で公開前検査に通す。"""

import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import zipfile


CHECK = Path(__file__).resolve().with_name("check-release-asset-contract.sh")
MEMBERS = ("KatanA.exe", "kdv-office-worker.exe")


def pe_header(machine=0x8664):
    header = bytearray(128)
    header[:2] = b"MZ"
    struct.pack_into("<I", header, 0x3C, 64)
    struct.pack_into("<4sH", header, 64, b"PE\0\0", machine)
    return header


class WindowsAssetContract(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.archive = self.root / "KatanA-windows-x86_64.zip"
        self.entries = {name: pe_header() for name in MEMBERS}
        # 検査の呼び出し元に unzip があっても、検査プロセスからは参照させない。
        (self.root / "dirname").symlink_to(shutil.which("dirname"))

    def check_zip(self, windows=True):
        interpreter = self.root / ("python" if windows else "python3")
        if not interpreter.exists():
            interpreter.symlink_to(sys.executable)
        env = dict(os.environ, PATH=str(self.root), OS="Windows_NT" if windows else "")
        return subprocess.run(
            [shutil.which("bash"), str(CHECK), "windows", str(self.archive)],
            capture_output=True, text=True, env=env, check=False,
        )

    def write_zip(self, entries):
        with zipfile.ZipFile(self.archive, "w") as archive:
            for name, data in entries.items():
                archive.writestr(name, data)

    def test_valid_zip_without_unzip(self):
        self.write_zip(self.entries)
        for windows in (True, False):
            with self.subTest(windows=windows):
                result = self.check_zip(windows)
                self.assertEqual(result.returncode, 0, result.stderr)
                for name in MEMBERS:
                    self.assertIn(f"OK: {name}: x86_64", result.stdout)
                self.assertIn("Windows zip contract satisfied", result.stdout)

    def test_each_binary_is_required_by_exact_path(self):
        for name in MEMBERS:
            for replacement in (None, "bin/" + name, name.upper()):
                with self.subTest(name=name, replacement=replacement):
                    entries = self.entries.copy()
                    data = entries.pop(name)
                    if replacement:
                        entries[replacement] = data
                    self.write_zip(entries)
                    result = self.check_zip()
                    self.assertEqual(result.returncode, 1)
                    self.assertIn(name, result.stdout)
                    self.assertIn("ASSET CONTRACT VIOLATION", result.stderr)

    def test_each_binary_must_be_x86_64(self):
        for name in MEMBERS:
            with self.subTest(name=name):
                self.write_zip({**self.entries, name: pe_header(0x014C)})
                result = self.check_zip()
                self.assertEqual(result.returncode, 1)
                self.assertIn(f"{name} architectures=", result.stdout)
                self.assertIn("ASSET CONTRACT VIOLATION", result.stderr)

    def test_corrupt_zip_is_rejected(self):
        self.archive.write_bytes(b"PK")
        result = self.check_zip()
        self.assertEqual(result.returncode, 1)
        self.assertIn("ASSET CONTRACT VIOLATION", result.stderr)
