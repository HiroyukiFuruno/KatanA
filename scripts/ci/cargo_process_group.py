from __future__ import annotations

import os
from pathlib import Path
import shutil
import signal
import subprocess
import time


def run_process_group(
    command: list[str],
    cwd: Path,
    environment: dict[str, str],
    inherited_fds: tuple[int, ...] = (),
) -> int:
    """Run an owned command group and wait for it after forwarding termination."""
    process = None
    handled_signals = [signal.SIGINT, signal.SIGTERM]
    if hasattr(signal, "SIGBREAK"):
        handled_signals.append(signal.SIGBREAK)
    previous_handlers = {signum: signal.getsignal(signum) for signum in handled_signals}
    pending_signals = []

    def forward_and_wait(signum, _frame):
        pending_signals.append(signum)
        if process is not None and (os.name == "posix" or process.poll() is None):
            _signal_group(process, signum)

    for signum in handled_signals:
        signal.signal(signum, forward_and_wait)
    try:
        options = {"cwd": cwd, "env": environment}
        if os.name == "posix":
            options["start_new_session"] = True
            if inherited_fds:
                options["pass_fds"] = inherited_fds
        elif os.name == "nt":
            options["creationflags"] = getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0)
            if Path(command[0]).name == command[0]:
                # WHY: CreateProcessのSystem32優先検索を避け、指定されたPATHのproducerを実行する。
                executable = shutil.which(command[0], path=environment.get("PATH", ""))
                if executable is None:
                    raise FileNotFoundError(f"producer executable not found on PATH: {command[0]}")
                command = [str(Path(executable).absolute()), *command[1:]]
        process = subprocess.Popen(command, **options)
        if pending_signals:
            _signal_group(process, pending_signals[-1])
        return_code = process.wait()
        if os.name == "posix":
            _wait_for_process_group_exit(process.pid)
        if pending_signals:
            raise SystemExit(128 + pending_signals[0])
        return return_code
    except BaseException:
        if process is not None and process.poll() is None:
            _signal_group(process, signal.SIGTERM)
            process.wait()
        raise
    finally:
        for signum, handler in previous_handlers.items():
            signal.signal(signum, handler)


def _signal_group(process: subprocess.Popen, signum: int) -> None:
    if os.name == "posix":
        try:
            os.killpg(process.pid, signum)
        except ProcessLookupError:
            pass
        return
    if process.poll() is not None:
        return
    if os.name == "nt":
        control_break = getattr(signal, "CTRL_BREAK_EVENT", None)
        if control_break is not None:
            try:
                process.send_signal(control_break)
                return
            except OSError:
                # WHY: 制御イベントを送れない環境では子を殺さず完了までleaseを維持する。
                return
        return
    process.terminate()


def _wait_for_process_group_exit(process_group_id: int) -> None:
    while True:
        try:
            result = subprocess.run(
                ["ps", "-axo", "pgid=,stat="], capture_output=True, text=True, check=True
            )
            group_is_live = any(
                int(fields[0]) == process_group_id and "Z" not in fields[1]
                for line in result.stdout.splitlines()
                if (fields := line.split()) and len(fields) >= 2
            )
        except (OSError, subprocess.CalledProcessError, ValueError, IndexError):
            # WHY: 群の終了を確認できない場合はleaseを解放せず保護を継続する。
            group_is_live = True
        if not group_is_live:
            return
        time.sleep(0.05)
