from __future__ import annotations

from pathlib import Path
from document_format_policy import fail


def require_markers(path: Path, markers: tuple[str, ...]) -> None:
    text = path.read_text(encoding="utf-8")
    for marker in markers:
        if marker not in text:
            fail(f"{path} is missing required marker: {marker}")


def require_markers_across(paths: list[Path], markers: tuple[str, ...]) -> None:
    text = "\n".join(path.read_text(encoding="utf-8") for path in paths)
    for marker in markers:
        if marker not in text:
            joined = ", ".join(str(path) for path in paths)
            fail(f"[{joined}] is missing required marker: {marker}")


def reject_markers(paths: list[Path], markers: tuple[str, ...]) -> None:
    for path in paths:
        text = path.read_text(encoding="utf-8").lower()
        for marker in markers:
            if marker in text:
                fail(f"{path} contains forbidden document ownership marker: {marker}")


def source_files(root: Path, relative: str) -> list[Path]:
    return sorted((root / relative).rglob("*.rs"))
