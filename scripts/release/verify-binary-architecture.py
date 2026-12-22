#!/usr/bin/env python3
"""Verify release executables match KatanA's declared platform architectures."""

from __future__ import annotations

import argparse
import plistlib
import struct
import tarfile
import zipfile
from pathlib import Path
from binary_header import (
    CPU_ARCH, ContractError, EXPECTED_MEMBERS, LC_BUILD_VERSION, LC_VERSION_MIN_MACOSX,
    MINIMUM_MACOS_VERSION, detect_architectures, detect_macho_architectures,
    detect_macos_minimum_versions, format_version, macho_slices, read_fat_macho,
    read_fat_macho_slices, read_u32, thin_macho_minimum_version, unpack_macho_version,
)


def read_archive_members(platform: str, path: Path) -> list[tuple[str, bytes, bool]]:
    names = EXPECTED_MEMBERS[platform]
    if platform == "linux":
        with tarfile.open(path, "r:gz") as archive:
            return [read_tar_member(archive, name) for name in names]
    with zipfile.ZipFile(path) as archive:
        return [read_zip_member(archive, name, platform) for name in names]


def read_tar_member(archive: tarfile.TarFile, name: str) -> tuple[str, bytes, bool]:
    member = archive.getmember(name)
    stream = archive.extractfile(member)
    if stream is None:
        raise ContractError(f"archive member is not a file: {name}")
    return name, stream.read(), bool(member.mode & 0o111)


def read_zip_member(
    archive: zipfile.ZipFile, name: str, platform: str
) -> tuple[str, bytes, bool]:
    info = archive.getinfo(name)
    unix_mode = info.external_attr >> 16
    executable = platform == "windows" or bool(unix_mode & 0o111)
    return name, archive.read(info), executable


def verify(platform: str, path: Path) -> list[str]:
    required = {"arm64", "x86_64"} if platform == "macos" else {"x86_64"}
    messages = []
    for name, data, executable in read_archive_members(platform, path):
        if not executable:
            raise ContractError(f"{name} is not executable")
        architectures = detect_architectures(data)
        if architectures != required:
            raise ContractError(
                f"{name} architectures={sorted(architectures)} required={sorted(required)}"
            )
        detail = ",".join(sorted(architectures))
        if platform == "macos":
            versions = detect_macos_minimum_versions(data)
            mismatches = {
                architecture: version
                for architecture, version in versions.items()
                if version != MINIMUM_MACOS_VERSION
            }
            if mismatches:
                rendered = ", ".join(
                    f"{architecture}={format_version(version)}"
                    for architecture, version in sorted(mismatches.items())
                )
                raise ContractError(
                    f"{name} minimum macOS versions ({rendered}) must equal "
                    f"{format_version(MINIMUM_MACOS_VERSION)}"
                )
            detail += f" minos={format_version(MINIMUM_MACOS_VERSION)}"
        messages.append(f"{name}: {detail}")
    if platform == "macos":
        verify_macos_info_plist(path)
    return messages


def verify_macos_info_plist(path: Path) -> None:
    with zipfile.ZipFile(path) as archive:
        payload = archive.read("KatanA Desktop.app/Contents/Info.plist")
    plist = plistlib.loads(payload)
    actual = plist.get("LSMinimumSystemVersion")
    expected = ".".join(str(component) for component in MINIMUM_MACOS_VERSION[:2])
    if actual != expected:
        raise ContractError(
            f"Info.plist LSMinimumSystemVersion={actual!r} required={expected!r}"
        )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("platform", choices=EXPECTED_MEMBERS)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    try:
        messages = verify(args.platform, args.archive)
    except (ContractError, KeyError, OSError, struct.error) as error:
        print(f"FAIL: binary architecture contract violation: {error}")
        return 1
    for message in messages:
        print(f"OK: {message}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
