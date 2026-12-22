"""Coordinate managed Cargo checks with target cleanup through a stable sidecar lock."""

from __future__ import annotations

from contextlib import contextmanager
import errno
import os
from pathlib import Path
import stat
import subprocess
import sys
import time
from cargo_lease_paths import (
    LeaseBusy, LeaseUnavailable, _create_and_validate_directory_chain, _directory_chain,
    _is_reparse_point, _runtime_directory, _runtime_location, _validate_directory_chain,
    _validate_directory_metadata, _windows_user_profile, lease_path,
)
from cargo_process_group import _signal_group, _wait_for_process_group_exit, run_process_group


try:
    import fcntl
except ImportError:  # WHY: Windowsでは後段のbyte-range lockを使う。
    fcntl = None

try:
    import msvcrt
except ImportError:
    msvcrt = None


def _open_lock(path: Path) -> int:
    flags = (
        os.O_CREAT | os.O_RDWR | getattr(os, "O_NOFOLLOW", 0)
        | getattr(os, "O_CLOEXEC", 0) | getattr(os, "O_NONBLOCK", 0)
    )
    descriptor = None
    try:
        try:
            existing = path.lstat()
        except FileNotFoundError:
            existing = None
        if existing is not None and (
            not stat.S_ISREG(existing.st_mode) or _is_reparse_point(existing)
        ):
            raise LeaseUnavailable("target lease path is not a regular non-symlink file")
        descriptor = os.open(path, flags, 0o600)
        metadata = os.fstat(descriptor)
    except OSError as error:
        if descriptor is not None:
            os.close(descriptor)
        raise LeaseUnavailable(f"could not open target lease ({path}): {error}") from error
    if (not stat.S_ISREG(metadata.st_mode) or _is_reparse_point(metadata)
            or metadata.st_nlink != 1):
        os.close(descriptor)
        raise LeaseUnavailable("target lease is not a private regular file")
    if existing is not None and (existing.st_dev, existing.st_ino) != (
        metadata.st_dev, metadata.st_ino
    ):
        os.close(descriptor)
        raise LeaseUnavailable("target lease changed while opening")
    if os.name != "nt":
        if metadata.st_uid != os.getuid() or stat.S_IMODE(metadata.st_mode) != 0o600:
            os.close(descriptor)
            raise LeaseUnavailable("target lease file owner or mode is unsafe")
    elif os.fstat(descriptor).st_size == 0:
        os.write(descriptor, b"\0")
    return descriptor


def _lock(descriptor: int, exclusive: bool, nonblocking: bool) -> None:
    if fcntl is not None and os.name == "posix":
        operation = fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH
        if nonblocking:
            operation |= fcntl.LOCK_NB
        try:
            fcntl.flock(descriptor, operation)
        except BlockingIOError as error:
            raise LeaseBusy("target lease is held by another managed operation") from error
        except OSError as error:
            raise LeaseUnavailable(f"could not lock target lease: {error}") from error
        return

    if msvcrt is None:
        raise LeaseUnavailable("no supported target lease lock is available")
    if not exclusive:
        # WHY: Windowsのbyte-range lockはexclusiveのみなのでmanaged checkも直列化する。
        exclusive = True
    mode = msvcrt.LK_NBLCK
    deadline = time.monotonic() + 60
    while True:
        try:
            os.lseek(descriptor, 0, os.SEEK_SET)
            msvcrt.locking(descriptor, mode, 1)
            return
        except OSError as error:
            contention_errors = {errno.EACCES, errno.EAGAIN, errno.EDEADLK}
            if error.errno not in contention_errors:
                raise LeaseUnavailable(f"target lease locking is unsupported: {error}") from error
            if nonblocking:
                raise LeaseBusy("target lease is held by another managed operation") from error
            if time.monotonic() >= deadline:
                raise LeaseUnavailable("timed out waiting for target lease") from error
            time.sleep(0.05)


def _unlock(descriptor: int) -> None:
    if fcntl is not None and os.name == "posix":
        fcntl.flock(descriptor, fcntl.LOCK_UN)
        return
    if msvcrt is None:
        raise LeaseUnavailable("no supported target lease lock is available")
    os.lseek(descriptor, 0, os.SEEK_SET)
    msvcrt.locking(descriptor, msvcrt.LK_UNLCK, 1)


@contextmanager
def target_lease(
    target: Path,
    *,
    exclusive: bool,
    nonblocking: bool = False,
    runtime_directory: Path | None = None,
):
    """Hold a stable target lease; its file lives outside the cleaned target."""
    descriptor = _open_lock(lease_path(target, runtime_directory))
    locked = False
    try:
        _lock(descriptor, exclusive, nonblocking)
        locked = True
        yield descriptor
    finally:
        try:
            if locked:
                _unlock(descriptor)
        finally:
            os.close(descriptor)


def cargo_target_directory(manifest: Path, environment: dict[str, str] | None = None) -> Path:
    """Resolve the effective Cargo target directory using Cargo metadata."""
    import json
    import subprocess

    manifest = manifest.resolve()
    env = os.environ.copy() if environment is None else environment
    command = [
        "cargo", "metadata", "--no-deps", "--format-version", "1", "--locked",
        "--manifest-path", str(manifest),
    ]
    try:
        result = subprocess.run(command, env=env, capture_output=True, text=True)
    except OSError as error:
        raise LeaseUnavailable(f"could not run cargo metadata: {error}") from error
    if result.returncode:
        raise LeaseUnavailable(f"cargo metadata failed: {result.stderr.strip()}")
    try:
        target = Path(json.loads(result.stdout)["target_directory"])
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise LeaseUnavailable(f"cargo metadata has no usable target directory: {error}") from error
    if not target.is_absolute() or target.is_symlink():
        raise LeaseUnavailable("Cargo target directory is not a safe absolute path")
    return target.resolve(strict=False)


def _run_managed_check(target: Path, command: list[str], cwd: Path,
                       environment: dict[str, str]) -> int:
    try:
        with target_lease(target, exclusive=False, nonblocking=True) as lease_fd:
            inherited_fds = (lease_fd,) if os.name == "posix" else ()
            return run_process_group(command, cwd, environment, inherited_fds)
    except LeaseUnavailable as error:
        print(f"Cargo target check refused safely: {error}", file=sys.stderr)
        return 75


def main() -> int:
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    arguments = parser.parse_args()
    command = arguments.command[1:] if arguments.command[:1] == ["--"] else arguments.command
    if not command:
        parser.error("a command is required after --")
    return _run_managed_check(arguments.target_dir, command, Path.cwd(), os.environ.copy())


if __name__ == "__main__":
    raise SystemExit(main())
