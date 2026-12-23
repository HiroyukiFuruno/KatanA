#!/usr/bin/env python3
"""Classify changes excluded from the product release workflow."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path


WORKFLOW = ".github/workflows/build-and-release.yml"
VERSION_FILES = {"Cargo.toml", "Cargo.lock", "CHANGELOG.md", "CHANGELOG.ja.md"}


def git(root: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=root, check=True, capture_output=True,
                          text=True).stdout


def paths_ignore(workflow: str) -> list[str]:
    lines = workflow.splitlines()
    matches = [index for index, line in enumerate(lines) if re.fullmatch(r" {4}paths-ignore:", line)]
    if len(matches) != 1:
        raise ValueError("Release workflow paths-ignore is ambiguous")
    patterns = []
    for line in lines[matches[0] + 1:]:
        if re.fullmatch(r" {6}- .+", line):
            pattern = line[8:].strip()
            if len(pattern) >= 2 and pattern[0] == pattern[-1] and pattern[0] in "'\"":
                pattern = pattern[1:-1]
            if not (pattern.startswith("**") and "/" not in pattern[2:]
                    or pattern.endswith("/**") and "*" not in pattern[:-3]
                    or "*" not in pattern and "?" not in pattern and "[" not in pattern
                    and "]" not in pattern and not pattern.startswith("!")):
                raise ValueError(f"Unsupported Release workflow paths-ignore pattern: {pattern}")
            patterns.append(pattern)
            continue
        if line and not line.startswith(" "):
            break
        if line and not line.startswith("      "):
            break
    if not patterns:
        raise ValueError("Release workflow paths-ignore is empty")
    return patterns


def ignored(path: str, patterns: list[str]) -> bool:
    for pattern in patterns:
        if pattern.startswith("**"):
            if path.endswith(pattern[2:]):
                return True
        elif pattern.endswith("/**"):
            prefix = pattern[:-3]
            if path.startswith(prefix + "/"):
                return True
        elif path == pattern:
            return True
    return False


def action_pin_only(root: Path, base: str, head: str) -> bool:
    diff = git(root, "diff", "--unified=0", "--no-renames", base, head, "--", WORKFLOW)
    changed = [line[1:] for line in diff.splitlines()
               if line.startswith(("+", "-")) and not line.startswith(("+++", "---"))]
    return bool(changed) and all(re.match(r"\s*(?:-\s*)?uses:\s*\S+", line) for line in changed)


def audit_ignore_only(root: Path, base: str, head: str) -> bool:
    old = git(root, "show", f"{base}:{WORKFLOW}")
    new = git(root, "show", f"{head}:{WORKFLOW}")
    marker = "    paths-ignore:\n"
    return old.count(marker) == 1 and new == old.replace(marker, marker + "      - 'deny.toml'\n", 1)


def classify(root: Path, base: str, head: str) -> bool:
    if subprocess.run(["git", "merge-base", "--is-ancestor", base, head], cwd=root).returncode != 0:
        raise ValueError("base is not an ancestor of head")
    if subprocess.run(["git", "diff", "--quiet", head, "HEAD", "--"], cwd=root).returncode != 0:
        raise ValueError("checkout HEAD tree does not match the requested head")
    return release_control_delta(root, base, head)


def release_control_delta(root: Path, base: str, head: str) -> bool:
    base_workflow = git(root, "show", f"{base}:{WORKFLOW}")
    patterns = paths_ignore(base_workflow)
    changed = [path for path in git(root, "diff", "--name-only", "-z", "--no-renames", base, head).split("\0") if path]
    if not changed:
        return False
    for path in changed:
        if Path(path).name in VERSION_FILES or path.endswith("/Info.plist"):
            return False
        if not ignored(path, patterns):
            return False
        if path == WORKFLOW and not (action_pin_only(root, base, head) or audit_ignore_only(root, base, head)):
            return False
    return True


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--root", type=Path, default=Path.cwd())
    args = parser.parse_args()
    try:
        result = classify(args.root.resolve(), args.base, args.head)
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"[WARN] Release change scope is ambiguous: {error}", file=sys.stderr)
        result = False
    print(f"release_control_only={'true' if result else 'false'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
