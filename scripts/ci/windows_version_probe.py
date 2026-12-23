from __future__ import annotations

from pathlib import Path
import subprocess
import tempfile
import time


MAX_VERSION_BYTES = 65536
def _run_version_process(command: list[str], root: Path, environment: dict[str, str],
                         stdout: Path, stderr: Path) -> None:
    with stdout.open("wb") as output, stderr.open("wb") as errors:
        try:
            process = subprocess.Popen(command, cwd=root, env=environment,
                                       stdout=output, stderr=errors)
        except OSError as error:
            raise ValueError("toolchain version is unavailable") from error
        deadline = time.monotonic() + 10
        while process.poll() is None and time.monotonic() < deadline:
            if stdout.stat().st_size > MAX_VERSION_BYTES or stderr.stat().st_size > MAX_VERSION_BYTES:
                process.kill()
                process.wait(timeout=2)
                raise ValueError("toolchain version output is too large")
            time.sleep(0.02)
        if process.poll() is None:
            process.kill()
            process.wait(timeout=2)
            raise ValueError("toolchain version timed out")
        if process.returncode != 0:
            raise ValueError("toolchain version is unavailable")
        if stdout.stat().st_size > MAX_VERSION_BYTES or stderr.stat().st_size > MAX_VERSION_BYTES:
            raise ValueError("toolchain version output is too large")


def _version(command: list[str], root: Path, environment: dict[str, str]) -> str:
    with tempfile.TemporaryDirectory() as directory:
        stdout = Path(directory) / "stdout"
        stderr = Path(directory) / "stderr"
        _run_version_process(command, root, environment, stdout, stderr)
        return _read_version_output(stdout)


def _read_version_output(stdout: Path) -> str:
    with stdout.open("rb") as stream:
        raw = stream.read(MAX_VERSION_BYTES + 1)
    if len(raw) > MAX_VERSION_BYTES:
        raise ValueError("toolchain version output is too large")
    try:
        return raw.decode("utf-8").strip()
    except (OSError, UnicodeError) as error:
        raise ValueError("toolchain version is unavailable") from error
