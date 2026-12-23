#!/usr/bin/env python3
"""Target-scoped Docker-volume manager for KatanA Issue #376.

No prune operation exists. Unknown or unlabelled volumes are never enumerated
as deletion candidates. CI caches remain persistent unless individually named.
"""

from __future__ import annotations

import argparse
from datetime import datetime
from datetime import timedelta
from datetime import timezone
import json
import os
from pathlib import Path
import subprocess
import sys
from volume_engine import (
    OWNER, OWNER_LABEL, PURPOSE_LABEL, RETENTION_DAYS, RUN_ID_RE, RUN_LABEL, docker,
    inspect_volume, list_owned_volumes, volume_refs,
)
from volume_evidence import cache_preview, evidence_tree_sha256, receipt_for


def cache_reference_details(name: str) -> list[dict] | None:
    try:
        container_ids = volume_refs(name)
    except (RuntimeError, OSError):
        return None
    details = []
    for container_id in container_ids:
        try:
            raw = json.loads(docker("inspect", container_id))
            state = raw[0].get("State", {}).get("Status") if len(raw) == 1 else None
        except (RuntimeError, json.JSONDecodeError, IndexError, AttributeError, TypeError):
            state = None
        details.append({"id": container_id, "state": state or "unknown"})
    return details


def inspect_ui_run(root: Path, run_id: str, now: datetime) -> dict:
    if not RUN_ID_RE.fullmatch(run_id):
        return {"run_id": run_id, "status": "retained", "reason": "invalid_run_id"}
    x11_name = f"katana-{run_id}-x11"
    evidence_name = f"katana-{run_id}-evidence"
    names = (x11_name, evidence_name)
    found: dict[str, dict] = {}
    for name in names:
        result = subprocess.run(["docker", "volume", "inspect", name], capture_output=True, text=True, check=False)
        if result.returncode == 0:
            parsed = json.loads(result.stdout)
            if len(parsed) == 1:
                found[name] = parsed[0]
    if set(found) != set(names):
        return {"run_id": run_id, "status": "retained", "reason": "volume_pair_incomplete"}
    expected = {x11_name: "ui-x11", evidence_name: "ui-evidence"}
    for name, purpose in expected.items():
        labels = found[name].get("Labels") or {}
        if labels.get(OWNER_LABEL) != OWNER or labels.get(PURPOSE_LABEL) != purpose or labels.get(RUN_LABEL) != run_id:
            return {"run_id": run_id, "status": "retained", "reason": "ownership_or_purpose_label_mismatch"}
    references = {name: volume_refs(name) for name in names}
    referenced = {name: refs for name, refs in references.items() if refs}
    if referenced:
        return {"run_id": run_id, "status": "retained", "reason": "container_reference", "references": referenced}
    exported, reason, exported_at = receipt_for(root, run_id, x11_name, evidence_name)
    if not exported:
        return {"run_id": run_id, "status": "retained", "reason": reason}
    if exported_at is None or exported_at > now - timedelta(days=RETENTION_DAYS):
        return {"run_id": run_id, "status": "retained", "reason": "within_evidence_retention"}
    return {"run_id": run_id, "status": "eligible", "reason": "exported_and_retention_elapsed",
            "volumes": list(names), "exported_at": exported_at.isoformat()}


def discover_runs(root: Path, names: list[str]) -> list[str]:
    candidates: set[str] = set()
    for name in names:
        if not name.startswith("katana-"):
            continue
        for suffix in ("-x11", "-evidence"):
            if name.endswith(suffix):
                candidates.add(name[len("katana-"):-len(suffix)])
    return sorted(candidates)


def cache_candidate(name: str) -> tuple[bool, str]:
    try:
        volume = inspect_volume(name)
    except RuntimeError:
        return False, "volume_missing"
    labels = volume.get("Labels") or {}
    if labels.get(OWNER_LABEL) != OWNER or labels.get(PURPOSE_LABEL) != "ci-cache":
        return False, "ownership_or_cache_label_mismatch"
    refs = volume_refs(name)
    if refs:
        return False, "container_reference" if len(refs) == 1 else "container_references"
    return True, "explicit_unreferenced_cache_target"


def print_json(value: object) -> None:
    print(json.dumps(value, ensure_ascii=False, indent=2))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2],
                        help=argparse.SUPPRESS)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("preview", help="preview managed UI-volume retention and references")
    record = commands.add_parser("record-export", help="record a successful evidence export for one owned UI run")
    record.add_argument("run_id")
    record.add_argument("--x11-volume", required=True)
    record.add_argument("--evidence-volume", required=True)
    clean_ui = commands.add_parser("delete-ui-run", help="delete one expired, exported UI run pair")
    clean_ui.add_argument("run_id")
    clean_cache = commands.add_parser("delete-cache", help="delete one named, unreferenced CI cache")
    clean_cache.add_argument("volume")
    args = parser.parse_args(argv)
    now = datetime.now(timezone.utc)
    if args.command == "record-export":
        run_id = args.run_id
        if (not RUN_ID_RE.fullmatch(run_id) or args.x11_volume != f"katana-{run_id}-x11" or
                args.evidence_volume != f"katana-{run_id}-evidence"):
            print_json({"status": "rejected", "reason": "run_volume_name_mismatch"})
            return 2
        for name, purpose in ((args.x11_volume, "ui-x11"), (args.evidence_volume, "ui-evidence")):
            labels = inspect_volume(name).get("Labels") or {}
            if labels.get(OWNER_LABEL) != OWNER or labels.get(PURPOSE_LABEL) != purpose or labels.get(RUN_LABEL) != run_id:
                print_json({"status": "rejected", "reason": "ownership_or_purpose_label_mismatch", "volume": name})
                return 2
        run_dir = args.root.resolve() / "tmp" / run_id
        evidence_hash = evidence_tree_sha256(run_dir / "evidence")
        receipt = {"schema_version": 1, "owner": OWNER, "run_id": run_id,
                   "x11_volume": args.x11_volume, "evidence_volume": args.evidence_volume,
                   "exported_at": now.isoformat(), "evidence_tree_sha256": evidence_hash}
        path = run_dir / "evidence-export-receipt.json"
        temporary = path.with_suffix(".json.tmp")
        temporary.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        os.replace(temporary, path)
        print_json({"status": "recorded", "receipt": str(path), "evidence_tree_sha256": evidence_hash})
        return 0
    if args.command == "preview":
        names = list_owned_volumes()
        runs = [inspect_ui_run(args.root.resolve(), run_id, now) for run_id in discover_runs(args.root, names)]
        caches = []
        for name in names:
            volume = inspect_volume(name)
            purpose = (volume.get("Labels") or {}).get(PURPOSE_LABEL)
            if purpose in {"ci-cache", "shared-ci-cache"}:
                caches.append(cache_preview(volume, cache_reference_details(name)))
        print_json({"retention_days": RETENTION_DAYS, "ui_runs": runs, "ci_caches": caches,
                    "unknown_volumes": "excluded_and_preserved"})
        return 0
    if args.command == "delete-ui-run":
        state = inspect_ui_run(args.root.resolve(), args.run_id, now)
        if state["status"] != "eligible":
            print_json(state)
            return 2
        for name in state["volumes"]:
            # WHY: 削除直前にも参照を再確認し、検証の開始との競合を防ぐ。
            refs = volume_refs(name)
            if refs:
                print_json({"run_id": args.run_id, "status": "retained", "reason": "container_reference",
                            "volume": name, "references": refs})
                return 2
            docker("volume", "rm", name)
        print_json({"run_id": args.run_id, "status": "deleted", "volumes": state["volumes"]})
        return 0
    if args.command == "delete-cache":
        allowed, reason = cache_candidate(args.volume)
        if not allowed:
            print_json({"volume": args.volume, "status": "retained", "reason": reason})
            return 2
        # WHY: 対象を一つに限定し、名前の再入力でも選択間違いを防ぐ。
        typed = input(f"Delete only CI cache {args.volume!r}? Type the exact volume name: ")
        if typed != args.volume:
            print_json({"volume": args.volume, "status": "retained", "reason": "confirmation_mismatch"})
            return 2
        allowed, reason = cache_candidate(args.volume)
        if not allowed:
            print_json({"volume": args.volume, "status": "retained", "reason": reason})
            return 2
        docker("volume", "rm", args.volume)
        print_json({"volume": args.volume, "status": "deleted"})
        return 0
    return 2


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        print(f"docker-volume-lifecycle: {error}", file=sys.stderr)
        raise SystemExit(1)
