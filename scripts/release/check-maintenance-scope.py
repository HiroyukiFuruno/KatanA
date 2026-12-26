#!/usr/bin/env python3
"""Bind same-version maintenance to a first-party, non-publishing PR checkout."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys


BRANCH = r"fix/(?:maintenance-[a-z0-9][a-z0-9-]*|github-owner-rename-[0-9]{8})"
RELEASE_WORKFLOW = ".github/workflows/build-and-release.yml"
GUARD_PATHS = {
    ".github/workflows/test-and-build.yml",
    ".github/workflows/file-length.yml",
    ".github/workflows/macos-evidence.yml",
    ".github/workflows/release-readiness.yml",
    "scripts/release/check-maintenance-scope.py",
    "scripts/release/archive_51.py",
    "scripts/release/archive_product_scope.py",
    "scripts/release/check-openspec-task-phase.py",
    "scripts/release/check-openspec-task-completion.py",
    "scripts/release/classify-release-change.py",
    "scripts/release/check-pr-ready.sh",
    "scripts/release/resolve-readiness-target.sh",
    "scripts/release/preflight.sh",
}


def git(*args):
    return subprocess.check_output(["git", *args])


def validate():
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
    repo = event["repository"]
    pr = event["pull_request"]
    base, head = pr["base"], pr["head"]
    if (
        base["repo"]["id"] != repo["id"] or head["repo"]["id"] != repo["id"]
        or repo["full_name"].casefold() != os.environ["GITHUB_REPOSITORY"].casefold()
        or base["ref"] != "master" or head["ref"] != os.environ["GITHUB_HEAD_REF"]
        or re.fullmatch(BRANCH, head["ref"]) is None
    ):
        raise ValueError("expected a first-party maintenance branch targeting master")
    base_sha, head_sha = base["sha"], head["sha"]
    if not all(re.fullmatch(r"[0-9a-f]{40}", sha) for sha in (base_sha, head_sha)):
        raise ValueError("invalid commit identity")
    if base_sha != os.environ["RELEASE_BASE_SHA"] or head_sha != os.environ["RELEASE_HEAD_SHA"]:
        raise ValueError("event and preflight commit identities differ")

    revisions = git("rev-list", "--parents", "-1", "HEAD").decode().split()
    if revisions[1:] != [base_sha, head_sha]:
        if not (
            revisions[0] == head_sha
            and subprocess.run(["git", "merge-base", "--is-ancestor", base_sha, head_sha]).returncode == 0
        ):
            raise ValueError("checkout is neither the exact GitHub PR merge nor an up-to-date PR head")

    validate_delta(base_sha, "HEAD", repo)


def validate_delta(base_sha, revision, repo):
    paths = git("diff", "--name-only", "--no-renames", "-z", base_sha, revision).decode().split("\0")
    for path in filter(None, paths):
        name = Path(path).name
        if path in GUARD_PATHS or name in {"Cargo.lock", "Info.plist", "CHANGELOG.md", "CHANGELOG.ja.md"}:
            raise ValueError(f"{path} requires the existing release validation")
        if name == "Cargo.toml":
            base_toml = git("show", f"{base_sha}:{path}")
            old = b'repository = "https://github.com/HiroyukiFuruno/KatanA"'
            new = f'repository = "https://github.com/{repo["full_name"]}"'.encode()
            if path != "Cargo.toml" or base_toml.count(old) != 1 or git("show", f"{revision}:{path}") != base_toml.replace(old, new):
                raise ValueError("only the workspace repository URL may change during this migration")
        if path == RELEASE_WORKFLOW:
            original = git("show", f"{base_sha}:{path}")
            old = b"github.actor == 'HiroyukiFuruno'"
            owner_id = repo["owner"]["id"]
            new = f"github.actor_id == '{owner_id}'".encode()
            if (
                repo["id"] != 1181564363 or owner_id != 58550284 or original.count(old) != 2
                or git("show", f"{revision}:{path}") != original.replace(old, new)
            ):
                raise ValueError("release workflow changes beyond the same-owner migration are not maintenance")


if __name__ == "__main__":
    try:
        validate()
    except (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.CalledProcessError) as error:
        print(f"Maintenance scope rejected: {error}", file=sys.stderr)
        sys.exit(1)
