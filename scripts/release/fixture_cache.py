from __future__ import annotations

from contextlib import contextmanager
import atexit
import hashlib
import os
from pathlib import Path
import subprocess
import threading
import tempfile
from typing import Callable
from typing import Iterator
from native_test_run_identity import environment_identity
from native_test_run_identity import source_identity
from fixture_outputs import _clear_runtime_outputs, _remove_owned_fixture_tree


MAX_ENTRIES = 8
class PreparedFixtureBuildCache:
    """Lease immutable fixture roots while allowing Cargo artifacts to stay warm."""

    def __init__(self, max_entries: int = MAX_ENTRIES) -> None:
        if max_entries <= 0 or max_entries > MAX_ENTRIES:
            raise ValueError("fixture cache entry limit is invalid")
        self._max_entries = max_entries
        self._entries: dict[str, tuple[Path, dict, tuple]] = {}
        self._lock = threading.RLock()
        self._active = False
        self._root = Path(tempfile.mkdtemp(prefix="katana-native-fixture-cache-"))

    def _entry(self, key: str, prepare: Callable[[Path], None]) -> tuple[Path, dict, tuple]:
        callback_identity = _callback_identity(prepare)
        entry = self._entries.get(key)
        if entry is None:
            if len(self._entries) >= self._max_entries:
                raise RuntimeError("fixture cache entry limit reached")
            root = (self._root / f"entry-{len(self._entries)}").resolve()
            root.mkdir()
            prepare(root)
            identity = _identity(root)
            if identity["source"].get("clean") is not True:
                raise RuntimeError("prepared fixture source is not clean")
            entry = (root, identity, callback_identity)
            self._entries[key] = entry
        return entry

    def _validate_entry(self, key: str, prepare: Callable[[Path], None]) -> Path:
        root, identity, previous_callback = self._entry(key, prepare)
        if _callback_identity(prepare) != previous_callback:
            raise RuntimeError("prepared fixture callback changed")
        if _identity(root) != identity:
            raise RuntimeError("prepared fixture source changed")
        _clear_runtime_outputs(root)
        return root

    @contextmanager
    def lease(self, key: str, prepare: Callable[[Path], None]) -> Iterator[Path]:
        if not isinstance(key, str) or not key:
            raise ValueError("fixture cache key is invalid")
        with self._lock:
            if self._active:
                raise RuntimeError("nested fixture cache lease is forbidden")
            root = self._validate_entry(key, prepare)
            self._active = True
            try:
                yield root
            finally:
                self._active = False
                if _identity(root) != self._entries[key][1]:
                    raise RuntimeError("prepared fixture source changed during lease")

    def close(self) -> None:
        with self._lock:
            if self._root.exists():
                _remove_owned_fixture_tree(self._root)
            self._entries.clear()


def _identity(root: Path) -> dict:
    environment = dict(os.environ)
    observed = environment_identity(root, environment)
    if observed.get("cargo") is None or observed.get("rustc") is None:
        raise RuntimeError("prepared fixture toolchain identity is unavailable")
    observed["environment"].pop("CARGO_TARGET_DIR", None)
    observed["environment"].pop("CARGO_BUILD_BUILD_DIR", None)
    return {"source": source_identity(root), "toolchain": observed}


def _callback_identity(callback: Callable[[Path], None]) -> tuple:
    code = getattr(callback, "__code__", None)
    if code is None:
        raise ValueError("fixture cache callback identity is unavailable")
    closure = tuple(repr(cell.cell_contents) for cell in (callback.__closure__ or ()))
    return (callback.__module__, callback.__qualname__, code.co_filename,
            code.co_firstlineno, hashlib.sha256(code.co_code).hexdigest(), closure)


_CACHE = PreparedFixtureBuildCache()
atexit.register(_CACHE.close)


def prepared_fixture(key: str, prepare: Callable[[Path], None]) -> Iterator[Path]:
    """Lease one process-local prepared fixture; callers still run Cargo every time."""
    return _CACHE.lease(key, prepare)


def _prepare_git_fixture(root: Path) -> None:
    (root / "scripts/screenshot").mkdir(parents=True)
    (root / ".gitignore").write_text("/target\n", encoding="utf-8")
    (root / "Cargo.lock").write_text("version = 4\n", encoding="utf-8")
    (root / "scripts/screenshot/Cargo.lock").write_text("version = 4\n", encoding="utf-8")
    environment = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    for command in (("init", "-q"), ("config", "user.name", "Fixture"),
                    ("config", "user.email", "fixture@example.invalid")):
        subprocess.run(["git", "-C", str(root), *command], env=environment, check=True,
                       capture_output=True)
    subprocess.run(["git", "-C", str(root), "add", "."], env=environment, check=True,
                   capture_output=True)
    subprocess.run(["git", "-C", str(root), "-c", "commit.gpgsign=false", "commit", "-qm",
                    "fixture"], env=environment, check=True, capture_output=True)


def _prepare_git_fixture_alt(root: Path) -> None:
    _prepare_git_fixture(root)
