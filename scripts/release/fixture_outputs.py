from __future__ import annotations

import os
import shutil
import stat
from pathlib import Path


MAX_SCAN_ENTRIES = 4096
MAX_SCAN_DEPTH = 32


def _clear_runtime_outputs(root: Path) -> None:
    """Remove only diagnostic/profile outputs, preserving Cargo build artifacts."""
    target = root / "target"
    if target.is_symlink():
        raise RuntimeError("fixture target directory is a symlink")
    deletions = []
    for path in (target / "inventory", root / "inventory", target / "report.json"):
        if path.is_symlink():
            raise RuntimeError("fixture runtime output is a symlink")
        if path.is_dir():
            deletions.append(("directory", path))
        elif path.exists():
            deletions.append(("file", path))
    profiles = _profile_outputs(target) if target.is_dir() else []
    deleted_directories = [path for kind, path in deletions if kind == "directory"]
    deletions.extend(("file", path) for path in profiles
                     if not any(parent in path.parents for parent in deleted_directories))
    _apply_runtime_deletions(deletions)


def _profile_outputs(target: Path) -> list[Path]:
    profiles = []
    scanned = 0
    for directory, child_directories, files in os.walk(target, topdown=True, followlinks=False):
        relative = Path(directory).relative_to(target)
        if len(relative.parts) > MAX_SCAN_DEPTH:
            raise RuntimeError("fixture target scan depth exceeded")
        scanned += len(child_directories) + len(files)
        if scanned > MAX_SCAN_ENTRIES:
            raise RuntimeError("fixture target scan entry limit exceeded")
        linked_directories = [Path(directory) / name for name in child_directories
                              if (Path(directory) / name).is_symlink()]
        if linked_directories:
            raise RuntimeError("fixture target contains a symlink directory")
        child_directories[:] = sorted(child_directories)
        for name in sorted(files):
            path = Path(directory) / name
            if path.suffix != ".profraw":
                continue
            if path.is_symlink() or not path.is_file():
                raise RuntimeError("fixture profile output is not a regular file")
            profiles.append(path)
    return profiles


def _apply_runtime_deletions(deletions: list[tuple[str, Path]]) -> None:
    for kind, path in deletions:
        if kind == "directory":
            shutil.rmtree(path)
        else:
            path.unlink()


def _remove_readonly_fixture_file(func, path, exc_info, root: Path) -> None:
    error = exc_info[1]
    candidate = Path(path)
    resolved = candidate.resolve(strict=False)
    if not (resolved == root or root in resolved.parents):
        raise error.with_traceback(exc_info[2])
    if (
        not isinstance(error, PermissionError)
        or getattr(error, "winerror", None) != 5
        or func not in (os.unlink, os.remove)
        or candidate.is_symlink()
        or not candidate.is_file()
        or candidate.stat().st_mode & stat.S_IWRITE
    ):
        raise error.with_traceback(exc_info[2])
    os.chmod(path, candidate.stat().st_mode | stat.S_IWRITE)
    func(path)


def _remove_owned_fixture_tree(root: Path) -> None:
    resolved_root = root.resolve()
    shutil.rmtree(
        root,
        onerror=lambda func, path, exc_info: _remove_readonly_fixture_file(
            func, path, exc_info, resolved_root
        ),
    )
