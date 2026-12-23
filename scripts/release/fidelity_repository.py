from __future__ import annotations

import hashlib
import os
import subprocess
import tomllib
from pathlib import Path
from typing import Any
from fidelity_schema import CRATES_IO_SOURCE, EXCLUDED_PARTS, RENDERER_PACKAGES, SOURCE_ROOTS, fail


def git_environment() -> dict[str, str]:
    local_names = subprocess.run(
        ["git", "rev-parse", "--local-env-vars"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    return {
        key: value
        for key, value in os.environ.items()
        if key not in local_names
        and not key.startswith(("GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"))
    }


def source_paths(root: Path) -> list[Path]:
    relative_paths: list[str] = []
    try:
        result = subprocess.run(
            ["git", "-C", str(root), "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", *SOURCE_ROOTS],
            check=False,
            capture_output=True,
            env=git_environment(),
        )
    except OSError as error:
        fail(f"cannot enumerate source tree with git: {error}")
    if result.returncode != 0:
        detail = result.stderr.decode(errors="replace").strip()
        fail(f"cannot enumerate source tree with git: {detail or 'git ls-files failed'}")
    relative_paths = [item.decode() for item in result.stdout.split(b"\0") if item]

    paths = []
    for relative in sorted(set(relative_paths)):
        path = Path(relative)
        if any(part in EXCLUDED_PARTS for part in path.parts):
            continue
        absolute = root / path
        if absolute.is_file():
            paths.append(absolute)
    return paths


def source_tree_sha256(root: Path) -> str:
    digest = hashlib.sha256()
    for path in source_paths(root):
        relative = path.relative_to(root).as_posix().encode()
        data = path.read_bytes()
        digest.update(len(relative).to_bytes(8, "big"))
        digest.update(relative)
        digest.update(len(data).to_bytes(8, "big"))
        digest.update(data)
    return digest.hexdigest()


def lock_packages(root: Path) -> dict[str, dict[str, Any]]:
    lock_path = root / "Cargo.lock"
    if not lock_path.is_file():
        fail(f"Cargo.lock is missing: {lock_path}")
    with lock_path.open("rb") as handle:
        lock = tomllib.load(handle)
    package_records = [
        package
        for package in lock.get("package", [])
        if isinstance(package, dict) and package.get("name") in RENDERER_PACKAGES
    ]
    packages = {str(package["name"]): package for package in package_records}
    if set(packages) != RENDERER_PACKAGES:
        fail("Cargo.lock must contain exactly the KDV, KRR, and KUC packages")
    if len(package_records) != len(RENDERER_PACKAGES):
        fail("Cargo.lock must resolve exactly one KDV, KRR, and KUC package")
    for name, package in packages.items():
        if package.get("source") != CRATES_IO_SOURCE or not isinstance(package.get("version"), str):
            fail(f"Cargo.lock {name} must resolve from canonical crates.io")
    return packages
