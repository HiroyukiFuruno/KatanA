from __future__ import annotations

from datetime import datetime
from datetime import timezone
import importlib.util
import json
import os
from pathlib import Path
import platform
import select
import sys
import uuid


ROOT = Path(__file__).resolve().parents[2]
TMP = ROOT / "tmp" / "pr405-resolution"
RELEASE = ROOT / "scripts" / "release"
RECORDER_PATH = RELEASE / "record-document-host-observation.py"


class WatchError(RuntimeError):
    pass


def now() -> str:
    return datetime.now(timezone.utc).isoformat()


def load_recorder():
    sys.path.insert(0, str(RELEASE)) if str(RELEASE) not in sys.path else None
    spec = importlib.util.spec_from_file_location("_private_host_recorder", RECORDER_PATH)
    if spec is None or spec.loader is None:
        raise WatchError("existing recorder could not be imported")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def safe_new(path: Path, label: str) -> None:
    if not path.is_absolute() or not path.resolve().is_relative_to(TMP.resolve()):
        raise WatchError(f"{label} must be under tmp/pr405-resolution")
    parent = path.parent
    if not parent.is_dir() or path.is_symlink() or path.exists():
        raise WatchError(f"{label} parent is missing or output already exists")
    current = TMP
    if current.is_symlink():
        raise WatchError("private tmp root must not be a symlink")
    for part in parent.relative_to(TMP).parts:
        current = current / part
        if current.is_symlink():
            raise WatchError(f"{label} path contains a symlink")


def output_names(label: str) -> tuple[str, ...]:
    return (label + "-start.receipt.json", label + ".start.json", label + "-open.receipt.json",
            label + ".ready.json", label + "-close-start.receipt.json", label + ".close-start.json",
            label + "-closed.receipt.json", label + ".closed.json", label + ".result.json")


def ensure_run_outputs(run: Path, label: str, stage: str) -> None:
    if stage == "close":
        for name in (label + ".start.json", label + ".ready.json", label + "-open.receipt.json"):
            p = run / name
            if p.is_symlink() or not p.is_file():
                raise WatchError(f"required prior evidence missing or unsafe: {name}")
        names = output_names(label)[4:]
    else:
        names = output_names(label)
    if any((run / name).exists() or (run / name).is_symlink() for name in names):
        raise WatchError("recorder output already exists; refusing overwrite")


class Status:
    def __init__(self, path: Path, log: Path, stage: str, run: Path, label: str):
        safe_new(path, "status file")
        safe_new(log, "log file")
        if path.resolve() == log.resolve():
            raise WatchError("status and log paths must differ")
        self.path, self.log_path = path, log
        self.owner, self.last = str(uuid.uuid4()), None
        self.log = log.open("x", encoding="utf-8")
        self.base = {"schema": "private-native-observation-watch-v1", "stage": stage,
                     "run_directory": str(run), "label": label, "watch_id": self.owner}
        self.write("preparing", False)

    def write(self, state: str, ready: bool, **details) -> None:
        if state == self.last:
            return
        row = {**self.base, "state": state, "watcher_ready": ready,
               "updated_at": now(), **details}
        if self.path.exists():
            if self.path.is_symlink():
                raise WatchError("status file was replaced")
            try:
                old = json.loads(self.path.read_text(encoding="utf-8"))
            except (OSError, UnicodeError, json.JSONDecodeError) as error:
                raise WatchError("status file became unreadable") from error
            if old.get("watch_id") != self.owner:
                raise WatchError("status file ownership changed")
        temp = self.path.with_name("." + self.path.name + "." + self.owner + ".tmp")
        if temp.exists() or temp.is_symlink():
            raise WatchError("status temporary output already exists")
        with temp.open("x", encoding="utf-8") as stream:
            json.dump(row, stream, ensure_ascii=False, allow_nan=False, indent=2)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temp, self.path)
        self.log.write(json.dumps(row, ensure_ascii=False, allow_nan=False) + "\n")
        self.log.flush()
        os.fsync(self.log.fileno())
        self.last = state
        if ready:
            print("HOST_WATCH_READY " + json.dumps(
                row, ensure_ascii=False, allow_nan=False, separators=(",", ":")), flush=True)
        elif state == "finished":
            print("HOST_WATCH_DONE " + json.dumps(
                row, ensure_ascii=False, allow_nan=False, separators=(",", ":")), flush=True)

    def close(self):
        self.log.close()


class ReceiptWatch:
    def __init__(self, directory: Path):
        if platform.system() != "Darwin" or not hasattr(select, "kqueue"):
            raise WatchError("macOS vnode receipt watcher required")
        if directory.is_symlink() or not directory.is_dir():
            raise WatchError("receipt directory missing or unsafe")
        self.queue = select.kqueue()
        self.fd = os.open(directory, os.O_RDONLY)
        event = select.kevent(self.fd, filter=select.KQ_FILTER_VNODE,
                              flags=select.KQ_EV_ADD | select.KQ_EV_CLEAR,
                              fflags=select.KQ_NOTE_WRITE | getattr(select, "KQ_NOTE_RENAME", 0))
        self.queue.control([event], 0, 0)

    def wait(self, seconds: float):
        self.queue.control(None, 1, max(0.0, seconds))

    def close(self):
        self.queue.close()
        os.close(self.fd)
