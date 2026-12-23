"""Verify the real shell environment defaults without invoking Cargo."""

import os
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile
import unittest


SCRIPT = Path(__file__).with_name("build-environment.sh")
RUNNER = Path(__file__).with_name("run.sh")


class BuildEnvironmentFilesystem(unittest.TestCase):
    @unittest.skipUnless(sys.platform == "darwin", "macOS system temporary alias")
    def test_runner_preserves_external_tmp_target_with_spaces(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir="/tmp") as directory:
            target = Path(directory) / "external target"
            environment = dict(os.environ) | {
                "CARGO_TARGET_DIR": str(target),
                "RUSTFLAGS": "-C katana_invalid_codegen_option",
            }
            environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("katana_invalid_codegen_option", result.stderr)
            self.assertTrue((target.resolve() / "CACHEDIR.TAG").is_file())
            self.assertTrue((target.resolve() / "screenshot-fixtures/representative-with-external-hyperlink.pptx").is_file())

    @unittest.skipUnless(os.name == "posix", "filesystem symlink regression")
    def test_runner_rejects_linked_fixture_before_writing(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            parent = Path(directory)
            target = parent / "target"
            initializer = root / "scripts/ci/cargo_target_init.py"
            initialized = subprocess.run(["python3", str(initializer), str(target)], cwd=root,
                                         capture_output=True, text=True)
            self.assertEqual(0, initialized.returncode, initialized.stderr)
            outside = parent / "outside"
            outside.mkdir()
            existing = outside / "representative-with-external-hyperlink.pptx"
            existing.write_bytes(b"existing fixture")
            before = hashlib.sha256(existing.read_bytes()).hexdigest()
            (target / "screenshot-fixtures").symlink_to(outside, target_is_directory=True)
            environment = dict(os.environ) | {"CARGO_TARGET_DIR": str(target)}
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(0, result.returncode)
            self.assertIn("fixture path contains symlink or junction", result.stderr)
            self.assertEqual(list(outside.iterdir()), [existing])
            self.assertEqual(before, hashlib.sha256(existing.read_bytes()).hexdigest())

    @unittest.skipUnless(os.name == "posix", "filesystem symlink regression")
    def test_runner_rejects_linked_fixture_file_without_touching_destination(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            parent = Path(directory)
            target = parent / "target"
            initialized = subprocess.run(["python3", str(root / "scripts/ci/cargo_target_init.py"),
                                          str(target)], cwd=root, capture_output=True, text=True)
            self.assertEqual(0, initialized.returncode, initialized.stderr)
            destination = parent / "original"
            destination.write_bytes(b"unchanged")
            before = hashlib.sha256(destination.read_bytes()).hexdigest()
            fixtures = target / "screenshot-fixtures"
            fixtures.mkdir()
            (fixtures / "representative-with-external-hyperlink.pptx").symlink_to(destination)
            environment = dict(os.environ) | {"CARGO_TARGET_DIR": str(target)}
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("fixture path contains symlink or junction", result.stderr)
            self.assertEqual(before, hashlib.sha256(destination.read_bytes()).hexdigest())

    @unittest.skipUnless(os.name == "posix", "filesystem hardlink regression")
    def test_runner_rejects_hardlinked_fixture_without_touching_destination(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            parent = Path(directory)
            target = parent / "target"
            initialized = subprocess.run(["python3", str(root / "scripts/ci/cargo_target_init.py"),
                                          str(target)], cwd=root, capture_output=True, text=True)
            self.assertEqual(0, initialized.returncode, initialized.stderr)
            destination = parent / "original"
            destination.write_bytes(b"unchanged")
            before = hashlib.sha256(destination.read_bytes()).hexdigest()
            fixtures = target / "screenshot-fixtures"
            fixtures.mkdir()
            os.link(destination, fixtures / "representative-with-external-hyperlink.pptx")
            environment = dict(os.environ) | {"CARGO_TARGET_DIR": str(target)}
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("fixture path is not an unshared regular destination", result.stderr)
            self.assertEqual(before, hashlib.sha256(destination.read_bytes()).hexdigest())

    def flags(self, supplied: str | None, encoded: str = "", platform: str = "darwin") -> tuple[str, str]:
        environment = dict(os.environ)
        environment.pop("RUSTFLAGS", None)
        if supplied is not None:
            environment["RUSTFLAGS"] = supplied
        environment["CARGO_ENCODED_RUSTFLAGS"] = encoded
        result = subprocess.run(
            ["bash", "-eu", "-c", 'OSTYPE="$2"; source "$1"; printf "%s\\0%s\\0" "${RUSTFLAGS-__unset__}" "$CARGO_ENCODED_RUSTFLAGS"',
             "build-environment-test", str(SCRIPT), platform],
            env=environment, capture_output=True, check=True,
        )
        flags, preserved, terminator = result.stdout.decode().split("\0")
        self.assertEqual(terminator, "")
        return flags, preserved

    def test_unset_flags_match_strict_just_default(self):
        self.assertEqual(self.flags(None), ("-D warnings", ""))

    def test_explicit_flags_and_empty_value_are_preserved(self):
        for flags in ("", "-D warnings -C debuginfo=0"):
            with self.subTest(flags=flags):
                self.assertEqual(self.flags(flags), (flags, ""))

    def test_encoded_flags_are_not_removed_or_rewritten(self):
        encoded = "-C\x1fdebuginfo=0"
        self.assertEqual(self.flags(None, encoded), ("-D warnings", encoded))

    def test_other_platforms_preserve_unset_target_configuration(self):
        for platform in ("linux-gnu", "msys", "cygwin"):
            with self.subTest(platform=platform):
                self.assertEqual(self.flags(None, platform=platform), ("__unset__", ""))
                self.assertEqual(self.flags("", platform=platform), ("", ""))
                self.assertEqual(self.flags("-C target-feature=+crt-static", platform=platform),
                                 ("-C target-feature=+crt-static", ""))
