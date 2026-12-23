#!/usr/bin/env python3

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tomllib
from pathlib import Path
from document_contract_self_test import self_test
from document_evaluation import (
    release_evaluation_path, verify_external_hyperlink_fixture, verify_release_evaluation,
)
from document_format_policy import (
    CHANGE_NAME, FORBIDDEN_DIRECT_DEPENDENCIES, FORBIDDEN_DOCUMENT_MARKERS,
    FORBIDDEN_DOCUMENT_SURFACE_FILES, FORBIDDEN_KUC_SOURCE_MARKERS,
    FORBIDDEN_OFFICE_ENGINE_PACKAGE, REQUIRED_DEPENDENCIES, REQUIRED_FORMATS,
    REQUIRED_OFFICE_ENGINE, REQUIRED_OFFICE_ENGINE_PACKAGE, TARGET_VERSION, fail,
)
from document_markers import reject_markers, require_markers, require_markers_across, source_files
from document_ownership import verify_ownership
from document_registry import (
    declared_dependency_names, dependency_names, manifest_dependency_names,
    parse_requirement, reject_registry_package, verify_kdv_features,
    verify_macos_bundle_metadata, verify_registry_package,
)
from document_release_checks import verify_release_checks


def verify(root: Path, target_version: str) -> None:
    if target_version.removeprefix("v") != TARGET_VERSION:
        fail(
            f"multi-format document contract applies only to v{TARGET_VERSION}; "
            f"received v{target_version.removeprefix('v')}"
        )
    cargo_path = root / "Cargo.toml"
    lock_path = root / "Cargo.lock"
    with cargo_path.open("rb") as handle:
        cargo = tomllib.load(handle)
    with lock_path.open("rb") as handle:
        lock = tomllib.load(handle)
    with (root / "crates/katana-ui/Cargo.toml").open("rb") as handle:
        katana_ui_cargo = tomllib.load(handle)
    with release_evaluation_path(root).open(encoding="utf-8") as handle:
        verify_release_evaluation(json.load(handle))
    workspace_version = cargo.get("workspace", {}).get("package", {}).get("version")
    if workspace_version != TARGET_VERSION:
        fail(f"workspace version must be {TARGET_VERSION}; found {workspace_version}")
    dependencies = cargo.get("workspace", {}).get("dependencies", {})
    for name, expected in REQUIRED_DEPENDENCIES.items():
        actual = parse_requirement(dependencies.get(name), name)
        if actual != expected:
            fail(f"{name} must declare {expected[0]}.{expected[1]}.{expected[2]}; found {actual}")
        verify_registry_package(lock, name, expected)
    verify_registry_package(lock, REQUIRED_OFFICE_ENGINE_PACKAGE, REQUIRED_OFFICE_ENGINE)
    reject_registry_package(lock, FORBIDDEN_OFFICE_ENGINE_PACKAGE)
    verify_kdv_features(dependencies.get("katana-document-viewer"))
    verify_external_hyperlink_fixture(root)
    verify_macos_bundle_metadata(katana_ui_cargo)
    manifest_paths = [cargo_path, *sorted((root / "crates").rglob("Cargo.toml"))]
    forbidden_direct = (
        manifest_dependency_names(manifest_paths) & FORBIDDEN_DIRECT_DEPENDENCIES
    )
    if forbidden_direct:
        fail(
            "KatanA must not declare document engines directly: "
            + ", ".join(sorted(forbidden_direct))
        )

    verify_ownership(root)
    verify_release_checks(root)
    print("OK: KatanA multi-format document ownership and release contract is satisfied.")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("version", nargs="?", default=TARGET_VERSION)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    verify(args.root.resolve(), args.version)


if __name__ == "__main__":
    main()
