from __future__ import annotations

import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("classify-product-check-scope.py")


class ProductCheckScopeTests(unittest.TestCase):
    def run_case(self, *paths: str) -> str:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            subprocess.run(["git", "config", "user.email", "test@example.com"], cwd=root, check=True)
            subprocess.run(["git", "config", "user.name", "Test"], cwd=root, check=True)
            (root / "base.txt").write_text("base\n")
            subprocess.run(["git", "add", "."], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
            base = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
            for path in paths:
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text("change\n")
            subprocess.run(["git", "add", "."], cwd=root, check=True)
            subprocess.run(["git", "commit", "-qm", "change"], cwd=root, check=True)
            output = subprocess.check_output(
                ["python3", str(SCRIPT), "--base", base], cwd=root, text=True
            )
            return output.strip()

    def test_release_control_files_skip_product_checks(self):
        self.assertEqual(
            self.run_case("scripts/release/check-pr-ready.sh", ".github/workflows/release-readiness.yml"),
            "product_checks_skipped=true",
        )

    def test_product_and_broad_ci_changes_fail_closed(self):
        self.assertEqual(self.run_case("crates/katana-ui/src/lib.rs"), "product_checks_skipped=false")
        self.assertEqual(self.run_case(".github/workflows/test-and-build.yml"), "product_checks_skipped=false")


if __name__ == "__main__":
    unittest.main()
