from __future__ import annotations

import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path


class InspectionError(RuntimeError):
    pass


def _validate_launch_parent(expected_parent_pid: int, actual_parent_pid: int) -> None:
    if actual_parent_pid != expected_parent_pid:
        raise InspectionError("caller is not the launch parent")


def _start_time(pid: int) -> str:
    if sys.platform.startswith("linux"):
        try:
            raw = Path(f"/proc/{pid}/stat").read_text()
            # commは空白や括弧を含められるため、最後の") "からstat項目を数える。
            fields = raw[raw.rfind(") ") + 2 :].split()
            value = fields[19]  # proc stat field 22: starttime
            if not value.isdecimal():
                raise ValueError("invalid proc starttime")
            return value
        except FileNotFoundError as error:
            raise InspectionError(f"process {pid} disappeared during identity lookup") from error
        except (OSError, IndexError, ValueError) as error:
            raise InspectionError(f"cannot read kernel starttime for pid {pid}") from error
    if platform.system() == "Darwin":
        try:
            result = subprocess.run(
                ["ps", "-p", str(pid), "-o", "lstart="],
                check=True, capture_output=True, text=True,
            )
        except (OSError, subprocess.CalledProcessError) as error:
            raise InspectionError(f"cannot read kernel starttime for pid {pid}") from error
        value = result.stdout.strip()
        if not value:
            raise InspectionError(f"missing kernel starttime for pid {pid}")
        return value
    raise InspectionError(f"unsupported platform: {platform.system()}")


def _ps_snapshot(pgid: int | None = None) -> list[dict]:
    if platform.system() not in {"Darwin", "Linux"}:
        raise InspectionError(f"unsupported platform: {platform.system()}")
    if sys.platform.startswith("linux") and not Path("/proc").is_dir():
        raise InspectionError("Linux /proc is unavailable for kernel process identity checks")
    try:
        result = subprocess.run(
            ["ps", "-axo", "pid=,pgid=,stat=,%cpu=,rss=,lstart="],
            check=True, capture_output=True, text=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        raise InspectionError("ps process inventory failed") from error
    processes = []
    for line in result.stdout.splitlines():
        match = re.match(r"^\s*(\d+)\s+(\d+)\s+(\S+)\s+([\d.]+)\s+(\d+)\s+(.+?)\s*$", line)
        if not match:
            raise InspectionError(f"unparseable ps row: {line!r}")
        pid_text, pgid_text, state, cpu_text, rss_text, ps_start = match.groups()
        try:
            pid = int(pid_text)
            row_pgid = int(pgid_text)
        except ValueError as error:
            raise InspectionError(f"invalid ps identity row: {line!r}") from error
        if pgid is not None and row_pgid != pgid:
            continue
        # Darwinのps行自体にカーネル起動時刻が含まれる。別コマンドでPIDを
        # 再照合すると短命なプロセスが消える競合が起きる。
        if platform.system() == "Darwin":
            start = ps_start
        else:
            try:
                start = _start_time(pid)
            except InspectionError:
                proc_path = Path(f"/proc/{pid}")
                if not proc_path.exists():
                    continue
                raise
        try:
            cpu_value = float(cpu_text)
            rss_value = int(rss_text)
            if not state or not ps_start.strip() or cpu_value < 0 or rss_value < 0:
                raise ValueError("invalid ps field")
        except ValueError as error:
            raise InspectionError(f"invalid ps values for pid {pid}") from error
        processes.append({
            "pid": pid, "pgid": row_pgid, "state": state,
            "cpu_percent": cpu_value, "rss_kib": rss_value, "starttime": start,
        })
    return processes


def _load_receipt(path: Path) -> dict:
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
        if (receipt["platform"] != platform.system()
                or receipt["platform"] not in {"Darwin", "Linux"}
                or type(receipt["leader_pid"]) is not int
                or type(receipt["pgid"]) is not int
                or type(receipt["launch_parent_pid"]) is not int
                or not isinstance(receipt["leader_starttime"], str)
                or receipt["pgid"] != receipt["leader_pid"]
                or receipt["leader_pid"] <= 1
                or receipt["launch_parent_pid"] <= 0
                or not receipt["leader_starttime"]):
            raise ValueError("invalid leader process group")
        _validate_launch_parent(receipt["launch_parent_pid"], os.getppid())
        return receipt
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise InspectionError(f"invalid process receipt: {error}") from error


def _has_group_anchor(receipt: dict, members: list[dict], witnessed: dict[int, tuple[int, str]]) -> bool:
    leader = next((p for p in members if p["pid"] == receipt["leader_pid"]), None)
    if leader is not None and leader["starttime"] != receipt["leader_starttime"]:
        raise InspectionError("leader PID was reused")
    if leader is not None:
        return True
    return any(witnessed.get(p["pid"]) == (p["pgid"], p["starttime"]) for p in members)
