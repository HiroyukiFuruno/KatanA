from __future__ import annotations

import hashlib
import os
from pathlib import Path
import stat


class LeaseUnavailable(RuntimeError):
    """The lease cannot be safely acquired or its path is not trusted."""


class LeaseBusy(LeaseUnavailable):
    """Another managed operation currently owns an incompatible lease."""


def _runtime_location(override: Path | None = None) -> tuple[Path, Path]:
    if override is not None:
        directory = override
        anchor = Path(os.path.abspath(directory.parent))
    elif os.name == "nt":
        anchor = _windows_user_profile()
        directory = anchor / "AppData" / "Local" / "KatanA" / "target-leases"
    else:
        # WHY: XDG_RUNTIME_DIRやTMPDIRの差でcheckとcleanupのlease keyが分かれないよう、user homeに固定する。
        import pwd

        anchor = Path(pwd.getpwuid(os.getuid()).pw_dir).resolve()
        directory = anchor / ".cache" / "katana" / "target-leases"
    return directory, anchor


def _windows_user_profile() -> Path:
    import ctypes

    buffer = ctypes.create_unicode_buffer(32768)
    shell32 = ctypes.windll.shell32
    shell32.SHGetFolderPathW.argtypes = [
        ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_uint, ctypes.c_wchar_p,
    ]
    shell32.SHGetFolderPathW.restype = ctypes.c_long
    result = shell32.SHGetFolderPathW(None, 0x0028, None, 0, buffer)
    if result != 0 or not buffer.value:
        raise LeaseUnavailable(f"could not resolve the Windows user profile: HRESULT {result}")
    return Path(buffer.value).resolve(strict=True)


def _runtime_directory(override: Path | None = None) -> Path:
    directory, anchor = _runtime_location(override)
    _create_and_validate_directory_chain(directory, anchor)
    return directory


def _directory_chain(directory: Path, anchor: Path) -> list[Path]:
    anchor = Path(os.path.abspath(anchor))
    directory = Path(os.path.abspath(directory))
    try:
        relative = directory.relative_to(anchor)
    except ValueError as error:
        raise LeaseUnavailable("target lease directory escaped its user runtime root") from error
    paths = [anchor]
    for component in relative.parts:
        paths.append(paths[-1] / component)
    return paths


def _validate_directory_metadata(path: Path, final: bool) -> None:
    metadata = path.lstat()
    if not stat.S_ISDIR(metadata.st_mode) or _is_reparse_point(metadata):
        raise LeaseUnavailable("target lease directory contains a symlink or non-directory")
    if os.name != "nt":
        if metadata.st_uid != os.getuid():
            raise LeaseUnavailable("target lease directory has another owner")
        mode = stat.S_IMODE(metadata.st_mode)
        if final:
            if mode != 0o700:
                raise LeaseUnavailable("target lease directory must have mode 0700")
        elif mode & 0o022:
            raise LeaseUnavailable("target lease directory parent is writable by others")


def _validate_directory_chain(directory: Path, anchor: Path) -> None:
    paths = _directory_chain(directory, anchor)
    for index, path in enumerate(paths):
        _validate_directory_metadata(path, index == len(paths) - 1)


def _create_and_validate_directory_chain(directory: Path, anchor: Path) -> None:
    paths = _directory_chain(directory, anchor)
    for index, path in enumerate(paths):
        try:
            path.lstat()
        except FileNotFoundError:
            try:
                path.mkdir(mode=0o700)
            except FileExistsError:
                pass
        _validate_directory_metadata(path, index == len(paths) - 1)


def _is_reparse_point(metadata: os.stat_result) -> bool:
    attributes = getattr(metadata, "st_file_attributes", 0)
    reparse_flag = getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)
    return bool(attributes & reparse_flag)


def lease_path(target: Path, runtime_directory: Path | None = None) -> Path:
    canonical = target.expanduser().resolve(strict=False)
    planned_directory, _ = _runtime_location(runtime_directory)
    planned_directory = planned_directory.resolve(strict=False)
    try:
        planned_directory.relative_to(canonical)
    except ValueError:
        pass
    else:
        raise LeaseUnavailable("target lease directory must be outside the Cargo target")
    directory = _runtime_directory(runtime_directory).resolve(strict=True)
    identity_path = os.path.normcase(str(canonical))
    identity = hashlib.sha256(os.fsencode(identity_path)).hexdigest()
    return directory / f"{identity}.lock"
