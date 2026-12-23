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


class BuildEnvironmentBase(unittest.TestCase):
    def runner_target_assignments(self) -> str:
        return "\n".join(
            line for line in RUNNER.read_text().splitlines()
            if line.startswith((
                "BUILD_TARGET_DIR=",
                "SCREENSHOT_TARGET_DIR=",
                "EXTERNAL_HYPERLINK_FIXTURE=",
            ))
        )

    def evaluate_runner_targets(self, assignments: str, target: str | None) -> tuple[str, str, str]:
        environment = dict(os.environ)
        if target is None:
            environment.pop("CARGO_TARGET_DIR", None)
        else:
            environment["CARGO_TARGET_DIR"] = target
        script = (
            "set -euo pipefail\nREPO_ROOT=/fixed/katana-root\n"
            f"{assignments}\nprintf '%s\\0%s\\0%s\\0' "
            "\"$BUILD_TARGET_DIR\" \"$SCREENSHOT_TARGET_DIR\" "
            "\"$EXTERNAL_HYPERLINK_FIXTURE\"\n"
        )
        result = subprocess.run(["bash", "-c", script], env=environment,
                                capture_output=True, check=True, text=False)
        values = result.stdout.decode().split("\0")
        self.assertEqual(values[-1], "")
        return tuple(values[:3])

    def test_screenshot_runner_target_assignments_preserve_shell_path_semantics(self):
        assignments = self.runner_target_assignments()
        self.assertEqual(assignments.count("\n") + 1, 3)
        expected_default = (
            "/fixed/katana-root/target",
            "/fixed/katana-root/target/screenshot-harness",
            "/fixed/katana-root/target/screenshot-fixtures/representative-with-external-hyperlink.pptx",
        )
        cases = ((None, expected_default), ("", expected_default))
        cases += tuple((target, (target, f"{target}/screenshot-harness",
                                  f"{target}/screenshot-fixtures/representative-with-external-hyperlink.pptx"))
                       for target in ("/tmp/canonical output", "relative canonical output"))
        for target, expected in cases:
            with self.subTest(target=target):
                self.assertEqual(self.evaluate_runner_targets(assignments, target), expected)

    def test_screenshot_runner_respects_caller_target_and_separates_child_lock(self):
        source = RUNNER.read_text()
        self.assertIn('BUILD_TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"', source)
        self.assertIn('SCREENSHOT_TARGET_DIR="${BUILD_TARGET_DIR}/screenshot-harness"', source)
        self.assertIn('EXTERNAL_HYPERLINK_FIXTURE="${BUILD_TARGET_DIR}/screenshot-fixtures/', source)
        self.assertIn('CARGO_TARGET_DIR="${BUILD_TARGET_DIR}" cargo build --locked --release', source)
        self.assertIn('CARGO_TARGET_DIR="${SCREENSHOT_TARGET_DIR}" cargo build --locked --release', source)
        self.assertNotIn('BUILD_TARGET_DIR="${REPO_ROOT}/target"', source)

    def test_runner_rejects_unowned_target_before_creating_fixture(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            target = Path(directory) / "unowned-target"
            target.mkdir()
            marker = target / "keep"
            marker.write_text("unowned", encoding="utf-8")
            environment = dict(os.environ) | {"CARGO_TARGET_DIR": str(target)}
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("nonempty target has no ownership tag", result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "unowned")
            self.assertEqual(list(target.iterdir()), [marker])

    def test_runner_initializes_target_before_real_fixture_generation(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            target = Path(directory) / "new-target"
            environment = dict(os.environ) | {
                "CARGO_TARGET_DIR": str(target),
                "RUSTFLAGS": "-C katana_invalid_codegen_option",
            }
            environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("katana_invalid_codegen_option", result.stderr)
            self.assertTrue((target / "CACHEDIR.TAG").read_bytes().startswith(
                b"Signature: 8a477f597d28d172789f06886806bc55"))
            self.assertTrue((target / "screenshot-fixtures/representative-with-external-hyperlink.pptx").is_file())

    def test_legacy_fixture_is_regenerated_without_claiming_its_directory(self):
        root = RUNNER.parents[2]
        with tempfile.TemporaryDirectory(dir=root / "tmp") as directory:
            target = Path(directory) / "target"
            initializer = root / "scripts/ci/cargo_target_init.py"
            initialized = subprocess.run([sys.executable, str(initializer), str(target)], cwd=root,
                                         capture_output=True, text=True)
            self.assertEqual(0, initialized.returncode, initialized.stderr)
            old = target / "screenshot-fixtures/representative-with-external-hyperlink.pptx"
            generator = root / "scripts/screenshot/generate_external_hyperlink_pptx.py"
            original = root / "scripts/screenshot/fixtures/v0-22-38-multi-format/representative.pptx"
            generated = subprocess.run([sys.executable, str(generator), "--source", str(original),
                                        "--output", str(old)], cwd=root, capture_output=True, text=True)
            self.assertEqual(0, generated.returncode, generated.stderr)
            before = hashlib.sha256(original.read_bytes()).hexdigest()
            environment = dict(os.environ) | {"CARGO_TARGET_DIR": str(target),
                                              "RUSTFLAGS": "-C katana_invalid_codegen_option"}
            environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
            result = subprocess.run([str(RUNNER), "--help"], cwd=root, env=environment,
                                    capture_output=True, text=True, timeout=30)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("katana_invalid_codegen_option", result.stderr)
            self.assertEqual(before, hashlib.sha256(original.read_bytes()).hexdigest())
            with zipfile.ZipFile(old) as archive:
                relationships = archive.read("ppt/slides/_rels/slide1.xml.rels")
            self.assertIn(b"rIdKatanaExternalHyperlink", relationships)
            self.assertFalse((old.parent / "CACHEDIR.TAG").exists())
