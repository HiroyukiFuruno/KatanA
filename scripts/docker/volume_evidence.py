from __future__ import annotations

from datetime import datetime
from datetime import timezone
import hashlib
import json
from pathlib import Path
from volume_engine import OWNER, PURPOSE_LABEL


def cache_preview(volume: dict, references: list[dict] | None) -> dict:
    labels = volume.get("Labels") or {}
    usage = volume.get("UsageData")
    size_bytes = usage.get("Size") if isinstance(usage, dict) else None
    engine_ref_count = usage.get("RefCount") if isinstance(usage, dict) else None
    if not isinstance(size_bytes, int) or isinstance(size_bytes, bool) or size_bytes < 0:
        size_bytes = None
    if not isinstance(engine_ref_count, int) or isinstance(engine_ref_count, bool) or engine_ref_count < 0:
        engine_ref_count = None
    return {
        "volume": volume.get("Name"),
        "purpose": labels.get(PURPOSE_LABEL),
        "status": "persistent",
        "reason": "explicit_target_required" if labels.get(PURPOSE_LABEL) == "ci-cache" else "shared_cache_never_deleted",
        "deletion": "explicit_unreferenced_target_only" if labels.get(PURPOSE_LABEL) == "ci-cache" else "not_supported",
        "size_bytes": size_bytes,
        "size_status": "available" if size_bytes is not None else "unknown",
        "engine_reference_count": engine_ref_count,
        "referenced_containers": references,
        "reference_status": (
            "unknown" if references is None else
            "partial" if any(item.get("state") == "unknown" for item in references) else
            "known"
        ),
    }


def evidence_tree_sha256(path: Path) -> str:
    if not path.is_dir():
        raise ValueError("exported evidence directory is missing")
    digest = hashlib.sha256()
    files = sorted(path.rglob("*"), key=lambda item: item.relative_to(path).as_posix())
    for item in files:
        if item.is_symlink():
            raise ValueError("evidence export contains a symlink")
        if not item.is_file():
            continue
        relative = item.relative_to(path).as_posix().encode("utf-8")
        digest.update(len(relative).to_bytes(4, "big"))
        digest.update(relative)
        file_digest = hashlib.sha256()
        with item.open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                file_digest.update(chunk)
        digest.update(file_digest.digest())
    return digest.hexdigest()


def receipt_for(root: Path, run_id: str, x11_name: str, evidence_name: str) -> tuple[bool, str, datetime | None]:
    path = root / "tmp" / run_id / "evidence-export-receipt.json"
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
        if receipt.get("schema_version") != 1 or receipt.get("owner") != OWNER:
            return False, "invalid_export_receipt", None
        if (receipt.get("run_id") != run_id or receipt.get("x11_volume") != x11_name or
                receipt.get("evidence_volume") != evidence_name):
            return False, "receipt_volume_mismatch", None
        evidence_dir = path.parent / "evidence"
        actual = evidence_tree_sha256(evidence_dir)
        if receipt.get("evidence_tree_sha256") != actual:
            return False, "export_hash_mismatch", None
        exported = datetime.fromisoformat(receipt["exported_at"].replace("Z", "+00:00"))
        if exported.tzinfo is None:
            return False, "receipt_timestamp_missing_timezone", None
        return True, "evidence_exported", exported.astimezone(timezone.utc)
    except FileNotFoundError:
        return False, "evidence_not_exported", None
    except (AttributeError, KeyError, OSError, TypeError, ValueError, json.JSONDecodeError):
        return False, "invalid_export_receipt", None
