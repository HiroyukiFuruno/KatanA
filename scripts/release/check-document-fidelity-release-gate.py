#!/usr/bin/env python3
"""Bind the v0.22.42 release gate to the active document-fidelity change."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path
from fidelity_tasks import (
    AUTOMATED_APPROVAL_SHA256, BOOTSTRAP_ALLOWED, CHANGE_NAME, COMPLETED_TASK_ID_PATTERN,
    CRITICAL_REQUIRED, GateError, MODES, PACKAGED_HOST_ALLOWED, POST_RELEASE_HOST_ALLOWED,
    SOURCE_ALLOWED, SOURCE_EVIDENCE_GENERATION, SOURCE_HOST_IMPLEMENTATION_MARKERS,
    SOURCE_POST_PUBLICATION, SOURCE_UPSTREAM_DEFERRED, TARGET_VERSION, TASK_ID_PATTERN,
    completed_task_ids, declared_task_ids, task_file, verify_automated_approval,
    verify_host_implementation_markers,
)


def run_task_checker(tasks: Path, mode: str) -> int:
    checker = Path(__file__).with_name("check-openspec-task-completion.py")
    command = [sys.executable, str(checker), str(tasks)]
    allowed = {
        "pr-bootstrap": BOOTSTRAP_ALLOWED,
        "source": SOURCE_ALLOWED,
        "packaged-host": PACKAGED_HOST_ALLOWED,
        "post-release-host": POST_RELEASE_HOST_ALLOWED,
        "automated-release": SOURCE_ALLOWED,
        "post-release-automated": SOURCE_ALLOWED,
    }.get(mode)
    if allowed is not None:
        for task_id in sorted(allowed):
            command.extend(("--allow", task_id))
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.stdout:
        sys.stdout.write(result.stdout)
    if result.stderr:
        sys.stderr.write(result.stderr)
    return result.returncode


def run_acceptance_evidence_checker(repository_root: Path, *, host_scope: bool = False, phase: str = "prepublish") -> int:
    checker = Path(__file__).with_name("check-document-fidelity-acceptance-evidence.py")
    command = [
        sys.executable,
        str(checker),
        "--root",
        str(repository_root),
        "--evidence",
        str(tasks_evidence_path(repository_root, host_scope=host_scope, phase=phase)),
    ]
    if host_scope:
        command.extend(("--scope", "katana-host", "--phase", phase))
    result = subprocess.run(
        command,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.stdout:
        sys.stdout.write(result.stdout)
    if result.stderr:
        sys.stderr.write(result.stderr)
    return result.returncode


def tasks_evidence_path(repository_root: Path, *, host_scope: bool = False, phase: str = "prepublish") -> Path:
    tasks = task_file(repository_root)
    filename = "document-host-acceptance-v0.22.42.json" if host_scope else "document-acceptance-v0.22.42.json"
    if host_scope and phase == "postpublication":
        filename = "document-host-published-acceptance-v0.22.42.json"
    return tasks.parent / "evidence" / filename


def verify(version: str, mode: str, repository_root: Path) -> int:
    normalized_version = version.removeprefix("v")
    if normalized_version != TARGET_VERSION:
        return 0
    if mode not in MODES:
        raise GateError(f"unsupported document-fidelity release gate mode: {mode}")
    tasks = task_file(repository_root)
    missing = sorted(CRITICAL_REQUIRED - declared_task_ids(tasks))
    if missing:
        raise GateError(
            "critical release task IDs are missing from the bound change: "
            + ", ".join(missing)
        )
    if mode in {"automated-release", "post-release-automated"}:
        verify_automated_approval(repository_root)
    verify_host_implementation_markers(tasks, mode)
    task_result = run_task_checker(tasks, mode)
    if task_result != 0 or mode in {"pr-bootstrap", "source", "automated-release", "post-release-automated"}:
        if task_result == 0 and mode in {"automated-release", "post-release-automated"}:
            print("OK: automated release task contract; manual document QA is not verified and is not a publication prerequisite")
        return task_result
    if mode in {"packaged-host", "post-release-host"}:
        return run_acceptance_evidence_checker(repository_root, host_scope=True,
                                               phase="postpublication" if mode == "post-release-host" else "prepublish")
    evidence_result = run_acceptance_evidence_checker(repository_root)
    return evidence_result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("version")
    parser.add_argument("mode")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args()
    try:
        return verify(args.version, args.mode, args.root.resolve())
    except (GateError, OSError) as error:
        print(f"ERROR: document-fidelity release gate: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
