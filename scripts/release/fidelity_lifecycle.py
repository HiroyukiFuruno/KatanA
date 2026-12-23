from __future__ import annotations

import ntpath
from pathlib import Path
from typing import Any
from fidelity_geometry import require_finite_number
from fidelity_schema import MAX_NORMAL_CLOSE_MS, fail


def require_canonical_path(value: object, name: str) -> str:
    if not isinstance(value, str) or not value:
        fail(f"{name} must be a canonical executable path")
    if not (Path(value).is_absolute() or ntpath.isabs(value)):
        fail(f"{name} must be an absolute canonical executable path")
    if ".." in Path(value).parts or ".." in ntpath.normpath(value).split(ntpath.sep):
        fail(f"{name} must not contain parent traversal")
    if value != str(Path(value)) and value != ntpath.normpath(value):
        fail(f"{name} must be normalized")
    return value


def verify_normal_close_duration(record: dict[str, Any], name: str) -> None:
    duration = require_finite_number(record.get("close_ms"), f"{name}.close_ms")
    if duration > MAX_NORMAL_CLOSE_MS:
        fail(f"{name} normal close must be within {MAX_NORMAL_CLOSE_MS} ms")
