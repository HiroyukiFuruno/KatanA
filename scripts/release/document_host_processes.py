"""OSが返した子孫processだけを観測する。sidecar未観測と未使用は同じ0にしない。"""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess
from document_host_io import number
from document_host_io import require
from process_memory_sampler import process_identity
from process_memory_sampler import sample
from process_snapshot import observe_processes


def process_table(text: str) -> dict[int, tuple[int, float]]:
    records = {}
    for line in text.splitlines():
        if not line.strip():
            continue
        parts = line.split()
        require(len(parts) == 3, "OS process table fields differ")
        pid, parent, cpu = int(parts[0]), int(parts[1]), float(parts[2])
        require(pid > 0 and parent >= 0 and pid not in records, "OS process table identity invalid")
        number(cpu, "actual OS CPU percent")
        records[pid] = (parent, cpu)
    return records


def descendants(table: dict[int, tuple[int, float]], main_pid: int) -> set[int]:
    owned = {main_pid}
    while True:
        added = {pid for pid, (parent, _) in table.items() if parent in owned} - owned
        if not added:
            return owned - {main_pid}
        owned.update(added)


def signature(path: Path) -> tuple[int, int, int, int, int]:
    require(path.is_file() and not path.is_symlink(), "actual process executable must be regular")
    value = path.stat()
    return value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns, value.st_ctime_ns


class ProcessObserver:
    def __init__(self, main_pid: int, main: Path, worker: Path):
        require(main.is_absolute() and worker.is_absolute(), "actual main/worker paths required")
        self.main_pid, self.main, self.worker = main_pid, main, worker
        self.main_identity = process_identity(main_pid)
        require(self.main_identity["executable"] == str(main), "actual main process path differs")
        self.signatures = {path: signature(path) for path in (main, worker)}
        self.hashes = {}
        for path in (main, worker):
            with path.open("rb") as handle:
                self.hashes[path] = hashlib.file_digest(handle, "sha256").hexdigest()
        self.owned: dict[int, dict[str, str]] = {}

    def unchanged(self) -> None:
        for path, expected in self.signatures.items():
            require(signature(path) == expected, "actual main/worker inode/stat changed during observation")

    def snapshot(self, *, main_alive: bool = True) -> dict:
        return observe_processes(self, main_alive, process_identity, sample, descendants, process_table)

    def finish(self) -> dict:
        result = self.snapshot(main_alive=False)
        for path, expected in self.hashes.items():
            with path.open("rb") as handle:
                require(hashlib.file_digest(handle, "sha256").hexdigest() == expected, "actual executable bytes changed during observation")
        require(not result["children"], "owned child remains after normal main exit")
        return result
