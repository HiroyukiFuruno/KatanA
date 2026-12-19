"""中断時に残った自分の作業領域だけを次回の起動時に再検査する。"""
import json
import os
from pathlib import Path
import re
import secrets
import stat
import sys
import tempfile


def registry():
    root = Path(tempfile.gettempdir()).resolve() / f".katana-leases-{os.getuid()}"
    root.mkdir(mode=0o700, exist_ok=True)
    info = root.lstat()
    if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
        raise RuntimeError(f"unsafe scratch registry: {root}")
    return root


def active(group):
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return False
    return True


def check_identity(directory, token):
    if not isinstance(token, str) or not re.fullmatch(r"[0-9a-f]{32}", token):
        raise RuntimeError("invalid scratch identity")
    if directory.resolve() != directory:
        raise RuntimeError("scratch directory redirected")
    marker = directory / f".owner-{token}"
    if marker.is_symlink() or not marker.is_file():
        raise RuntimeError("scratch ownership marker changed")


def explicit_target(directory):
    for name in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
        if value := os.environ.get(name):
            target = Path(value).expanduser().resolve()
            if target.is_relative_to(directory) or directory.is_relative_to(target):
                return True
    return False


def retry(remove):
    import fcntl

    root = registry()
    for record in root.iterdir():
        if not re.fullmatch(r"katana-scratch-[a-z0-9_]{8}", record.name):
            continue
        try:
            with os.fdopen(os.open(record, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW)) as stream:
                info = os.fstat(stream.fileno())
                if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid()
                        or info.st_size > 256 or info.st_nlink != 1):
                    continue
                fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
                if not os.path.samestat(info, record.lstat()):
                    continue
                token, device, inode, *groups = json.load(stream)
                if any(type(n) is not int or n <= 0 for n in (device, inode, *groups)):
                    continue
                if any(active(group) for group in groups):
                    continue
                directory = root.parent / record.name
                if directory.exists() or directory.is_symlink():
                    check_identity(directory, token)
                    if explicit_target(directory):
                        continue
                    remove(directory, device, inode)
                record.unlink()
        except (FileNotFoundError, BlockingIOError):
            continue
        except (OSError, ValueError, TypeError, RuntimeError) as exc:
            print(f"Scratch lease retained {record}: {exc}", file=sys.stderr)


def register(directory, entry):
    import fcntl

    stream = (registry() / directory.name).open("x+")
    fcntl.flock(stream, fcntl.LOCK_EX)
    token = secrets.token_hex(16)
    (directory / f".owner-{token}").touch(exist_ok=False)
    json.dump([token, entry.st_dev, entry.st_ino], stream)
    stream.flush()
    return stream, token


def launch(fd, command):
    # 子のグループを記録してから本来のコマンドに置換する。親の強制終了にも備える。
    with os.fdopen(fd, "r+") as stream:
        stream.seek(0)
        identity = json.load(stream)
        stream.seek(0)
        json.dump([*identity, os.getpgrp()], stream)
        stream.truncate()
    try:
        os.execvp(command[0], command)
    except FileNotFoundError as exc:
        print(f"Could not start scratch command: {exc}", file=sys.stderr)
        raise SystemExit(127) from exc


if __name__ == "__main__":
    launch(int(sys.argv[1]), sys.argv[2:])
