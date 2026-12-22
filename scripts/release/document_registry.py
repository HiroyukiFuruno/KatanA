from __future__ import annotations

import re
import tomllib
from pathlib import Path
from document_format_policy import fail


def parse_requirement(value: object, name: str) -> tuple[int, int, int]:
    if isinstance(value, dict):
        forbidden = [key for key in ("path", "git") if key in value]
        if forbidden:
            fail(f"{name} uses forbidden dependency source: {forbidden[0]}")
        value = value.get("version")
    if not isinstance(value, str):
        fail(f"{name} must declare a crates.io version")
    match = re.fullmatch(r"=(\d+)\.(\d+)\.(\d+)", value)
    if match is None:
        fail(f"{name} must use one exact registry x.y.z requirement: {value}")
    return tuple(int(part) for part in match.groups())


def verify_registry_package(
    lock: dict[str, object], name: str, minimum: tuple[int, int, int]
) -> None:
    packages = [
        package
        for package in lock.get("package", [])
        if isinstance(package, dict) and package.get("name") == name
    ]
    if len(packages) != 1:
        fail(f"Cargo.lock must resolve exactly one {name} package; found {len(packages)}")
    package = packages[0]
    version = package.get("version")
    if not isinstance(version, str):
        fail(f"Cargo.lock {name} version is missing")
    parsed = tuple(int(part) for part in version.split("."))
    if parsed != minimum:
        fail(
            f"Cargo.lock {name} must resolve exactly "
            f"{minimum[0]}.{minimum[1]}.{minimum[2]}; found {version}"
        )
    source = package.get("source")
    if not isinstance(source, str) or not source.startswith("registry+"):
        fail(f"Cargo.lock {name} must resolve from a registry; found {source!r}")


def reject_registry_package(lock: dict[str, object], name: str) -> None:
    if any(
        isinstance(package, dict) and package.get("name") == name
        for package in lock.get("package", [])
    ):
        fail(f"Cargo.lock must not resolve retired registry package: {name}")


def verify_kdv_features(value: object) -> None:
    if isinstance(value, dict) and value.get("features"):
        fail("katana-document-viewer must not enable an application UI backend feature")


def verify_macos_bundle_metadata(value: object) -> None:
    if not isinstance(value, dict):
        fail("katana-ui manifest must be a TOML table")
    package = value.get("package")
    if not isinstance(package, dict):
        fail("katana-ui manifest must declare a package table")
    metadata = package.get("metadata")
    if not isinstance(metadata, dict):
        fail("katana-ui manifest must declare package metadata")
    bundle = metadata.get("bundle")
    if not isinstance(bundle, dict):
        fail("katana-ui manifest must declare bundle metadata")
    binaries = bundle.get("bin")
    if not isinstance(binaries, dict):
        fail("KatanA bundle metadata must be scoped to a binary")
    binary = binaries.get("KatanA")
    if not isinstance(binary, dict):
        fail("KatanA must use package.metadata.bundle.bin.KatanA metadata")
    if binary.get("name") != "KatanA Desktop":
        fail("KatanA macOS bundle name must be KatanA Desktop")


def dependency_names(value: object) -> set[str]:
    if not isinstance(value, dict):
        return set()
    names: set[str] = set()
    for key, child in value.items():
        if key.endswith("dependencies") and isinstance(child, dict):
            names.update(declared_dependency_names(child))
        names.update(dependency_names(child))
    return names


def declared_dependency_names(dependencies: dict[str, object]) -> set[str]:
    names: set[str] = set()
    for alias, declaration in dependencies.items():
        names.add(alias.replace("_", "-").lower())
        if isinstance(declaration, dict) and isinstance(declaration.get("package"), str):
            names.add(declaration["package"].replace("_", "-").lower())
    return names


def manifest_dependency_names(paths: list[Path]) -> set[str]:
    names: set[str] = set()
    for path in paths:
        with path.open("rb") as handle:
            names.update(dependency_names(tomllib.load(handle)))
    return names
