#!/usr/bin/env python3
"""Classify changes that cannot affect the product test matrix."""

from __future__ import annotations

import argparse
import subprocess
from pathlib import Path


ALLOWED_PREFIXES = ("scripts/release/",)
ALLOWED_PATHS = {
    ".github/scripts/check-docs-change-scope.sh",
    ".github/workflows/release-readiness.yml",
    "scripts/ci/classify-product-check-scope.py",
    "scripts/ci/test_classify_product_check_scope.py",
}


def git(root: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=root, check=True, capture_output=True, text=True
    ).stdout


def classify(root: Path, base: str, head: str) -> bool:
    if subprocess.run(["git", "merge-base", "--is-ancestor", base, head], cwd=root).returncode:
        return False
    if subprocess.run(["git", "diff", "--quiet", head, "HEAD", "--"], cwd=root).returncode:
        return False
    changed = [path for path in git(root, "diff", "--name-only", "-z", "--no-renames", base, head).split("\0") if path]
    return bool(changed) and all(
        path in ALLOWED_PATHS or path.startswith(ALLOWED_PREFIXES) for path in changed
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--root", type=Path, default=Path.cwd())
    args = parser.parse_args()
    print(f"product_checks_skipped={'true' if classify(args.root.resolve(), args.base, args.head) else 'false'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
