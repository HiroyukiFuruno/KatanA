#!/usr/bin/env python3
"""Bind versioned OpenSpec task completion to the current delivery phase."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path


V51 = ("0.22.51", "v0-22-51-dependency-refresh")
V52 = ("0.22.52", "v0-22-52-release-backlog")
PHASE_ALLOWLISTS = {
    V52: {
        "strict": set(),
        "pr-bootstrap": {"4.1", "4.2", "4.3", "4.4"},
        "release-artifact-pending": {"4.1", "4.2", "4.3", "4.4"},
        "post-release-evidence": set(),
    },
    V51: {
        "strict": set(),
        # WHY: 実行中の push と後続の審査・公開の成否を先に記録しない。
        "pr-bootstrap": {"4.4", "4.5", "4.6", "4.7", "4.8", "4.9", "4.10", "4.11"},
        "release-artifact-pending": {"4.7", "4.8", "4.9", "4.10", "4.11"},
        "post-release-evidence": {"4.10", "4.11"},
    },
    ("0.22.38", "v0-22-38-multi-format-document-viewer"): {
        "strict": set(),
        "pr-bootstrap": {"5.7", "7.5", "7.6", "7.7", "8.2", "8.4"},
    },
    ("0.22.39", "v0-22-39-office2pdf-official-intake"): {
        "strict": set(),
        "pr-bootstrap": {"3.1", "3.2", "3.3", "4.1"},
        "release-artifact-pending": {"4.1"},
        "post-release-evidence": set(),
    },
    ("0.22.40", "v0-22-40-pptx-external-hyperlink-intake"): {
        "strict": set(),
        "pr-bootstrap": {"3.3", "4.2", "4.3", "5.1"},
        "release-artifact-pending": {"5.1"},
        "post-release-evidence": set(),
    },
    ("0.22.41", "v0-22-41-document-viewer-defects"): {
        "strict": set(),
        "pr-bootstrap": set(),
        "release-artifact-pending": set(),
        "post-release-evidence": set(),
    },
    ("0.22.47", "v0-22-47-katana-contained-fixes"): {
        "strict": set(),
        "pr-bootstrap": {"6.2", "6.3", "6.4", "6.5", "6.6", "6.7"},
        "release-artifact-pending": {"6.3", "6.4", "6.5", "6.6", "6.7"},
        "post-release-evidence": {"6.5", "6.6", "6.7"},
    },
    ("0.22.43", "v0-22-43-document-ui-regressions"): {
        "strict": set(),
        # WHY: 実行中のpush結果はhook終了前には存在しないため、完了証跡だけを後段へ残す。
        "pr-bootstrap": {"8.2", "8.3", "8.4", "8.5", "8.6"},
        # WHY: 公開成果物が存在する前に、CI・merge・公開・後処理の集約結果を完了扱いしない。
        "release-artifact-pending": {"8.4", "8.5", "8.6"},
        "post-release-evidence": {"8.5", "8.6"},
    },
    ("0.22.44", "v0-22-44-document-loading-input-regressions"): {
        "strict": set(),
        # WHY: push終了証跡、Draft review、required CI、公開後証跡は各後続段階で回収する。
        "pr-bootstrap": {"1.3", "5.3", "5.4", "5.5", "5.6"},
        "release-artifact-pending": {"1.3", "5.5", "5.6"},
        "post-release-evidence": {"5.6"},
    },
    ("0.22.45", "v0-22-45-update-storage-preflight"): {
        "strict": set(),
        # WHY: 実装・reviewは必須とし、push終了と後続のPR・CI・公開証跡だけを各段階へ残す。
        "pr-bootstrap": {"3.3", "3.4", "3.5", "3.6"},
        "release-artifact-pending": {"3.5", "3.6"},
        "post-release-evidence": {"3.6"},
    },
    ("0.22.45", "v0-22-45-build-identity"): {
        "strict": set(),
        # WHY: 3.2はmergeまでの集約項目のため、公開workflow開始時点では未完了のまま検査する。
        "pr-bootstrap": {"3.1", "3.2", "3.3", "3.4", "3.5"},
        "release-artifact-pending": {"3.2", "3.3", "3.4", "3.5"},
        "post-release-evidence": {"3.5"},
    },
    ("0.22.46", "v0-22-46-startup-png-regex"): {
        "strict": set(),
        # WHY: push結果とPR・公開の証跡は、それぞれの操作後に回収する。
        "pr-bootstrap": {"5.2", "5.3", "5.4", "5.5", "5.6"},
        # WHY: 5.4はmergeを含む集約項目のため、公開前の検査時点では完了できない。
        "release-artifact-pending": {"5.4", "5.5", "5.6"},
        "post-release-evidence": {"5.6"},
    },
}


def validate_refresh(tasks: Path, parser: argparse.ArgumentParser, binding=V51) -> None:
    required = {"1.1", "1.2", "1.3", "2.1", "2.2", "2.3", "2.4", "2.5", "3.1"}
    required.update(f"4.{index}" for index in range(1, 12))
    if binding == V52:
        required = {"1.1", "1.2", "3.1"} | {f"2.{i}" for i in range(1, 10)} | {f"4.{i}" for i in range(1, 5)}
    seen = set()
    for line in tasks.read_text(encoding="utf-8").splitlines():
        match = re.match(r"^\s*-\s*\[([^\]])\]\s+(?:(\d+\.\d+)\b)?", line)
        if not match:
            continue
        status, number = match.groups()
        if not number and status not in "xX/":
            parser.error("unresolved feedback")
        if number:
            if number in seen:
                parser.error("duplicate release task")
            seen.add(number)
    if not required.issubset(seen):
        parser.error("missing release task")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("version")
    parser.add_argument("change_name")
    parser.add_argument("mode", choices=sorted(next(iter(PHASE_ALLOWLISTS.values()))))
    parser.add_argument("tasks", type=Path)
    args = parser.parse_args()

    tasks_path = args.tasks
    repository_root = Path(__file__).resolve().parents[2]
    binding = (args.version, args.change_name)
    phase_allowlists = PHASE_ALLOWLISTS.get(binding)
    if (
        phase_allowlists is None
        or args.mode not in phase_allowlists
    ):
        parser.error("phase exceptions are restricted to exact supported version and OpenSpec change pairs")
    expected_tasks = repository_root / "openspec/changes" / args.change_name / "tasks.md"
    if tasks_path.resolve() != expected_tasks.resolve():
        parser.error("phase exceptions are restricted to the canonical tasks.md path")

    if binding in (V51, V52):
        if args.mode == "post-release-evidence" and not expected_tasks.exists():
            from archive_51 import published_tasks

            tasks_path = published_tasks(*binding)
            args.mode = "strict"
        elif tasks_path.is_symlink() or expected_tasks.resolve() != expected_tasks:
            parser.error("canonical task location must not use symlinks")
        validate_refresh(tasks_path, parser, binding)
    if binding == ("0.22.47", "v0-22-47-katana-contained-fixes"):
        for line in tasks_path.read_text(encoding="utf-8").splitlines():
            if (re.match(r"^\s*-\s*\[([^xX/])\]\s+", line)
                    and not re.match(r"^\s*-\s*\[([^xX/])\]\s+\d+\.\d+\b", line)):
                parser.error("unnumbered incomplete feedback cannot be deferred")

    checker = Path(__file__).with_name("check-openspec-task-completion.py")
    command = [sys.executable, str(checker), str(tasks_path)]
    for task_id in sorted(phase_allowlists[args.mode]):
        command.extend(("--allow", task_id))
    return subprocess.run(command, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
