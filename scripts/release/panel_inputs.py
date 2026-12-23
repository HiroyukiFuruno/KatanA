from __future__ import annotations

import hashlib
import importlib.util
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
TMP = ROOT / "tmp" / "pr405-resolution"
RELEASE = ROOT / "scripts" / "release"
RECORDER_PATH = RELEASE / "record-document-host-observation.py"
WATCHER_PATH = RELEASE / "run-document-host-observation-watch.py"
OPERATION_PATH = RELEASE / "record-document-host-operation.py"
HTML_INPUT = TMP / "host-acceptance" / "requirements.html"
FIXTURE_PATH = RELEASE / "check-document-fidelity-acceptance-evidence.py"
ACTION_NAMES = frozenset({"cold", "open", "close", "operation-before", "operation-after",
                          "quit-start", "status"})
OPERATION_NAMES = frozenset({"scroll", "reload", "single_item", "page", "sheet", "slide"})
HTML_SHA256 = "c02d2d7a2420e4e15e3d98a044a310c67bc75fa858c95c4867b9c3f5d7aca012"


class PanelError(RuntimeError):
    """Raised when the fixed panel contract is violated."""


def _load(path: Path, name: str):
    if path.is_symlink() or not path.is_file():
        raise PanelError("required release helper is missing or unsafe")
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise PanelError("required release helper could not be loaded")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _sha(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _bundle_hash(path_text: str, expected: str) -> None:
    path = Path(path_text)
    if not path.is_absolute() or path.is_symlink() or not path.is_file() or _sha(path) != expected:
        raise PanelError("published bundle bytes differ from before identity")


def _json(path: Path) -> dict:
    if path.is_symlink() or not path.is_file():
        raise PanelError("required before snapshot is missing or unsafe")
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise PanelError("required before snapshot is malformed")
    return value


def validate_cli_path(path: Path, label: str) -> Path:
    if not path.is_absolute() or path.is_symlink() or not path.exists():
        raise PanelError(f"{label} must be an existing absolute path")
    return path.resolve(strict=True)
