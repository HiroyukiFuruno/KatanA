from __future__ import annotations

import tempfile
from pathlib import Path
from document_evaluation import release_evaluation_path, verify_release_evaluation
from document_format_policy import CHANGE_NAME, REQUIRED_FORMATS
from document_markers import require_markers_across
from document_registry import (
    dependency_names, manifest_dependency_names, parse_requirement, verify_kdv_features,
    verify_macos_bundle_metadata,
)


def self_test() -> None:
    assert parse_requirement("=0.5.5", "kdv") == (0, 5, 5)
    assert parse_requirement({"version": "=0.5.5"}, "kdv") == (0, 5, 5)
    try:
        verify_kdv_features({"version": "=0.5.5", "features": ["egui"]})
    except SystemExit:
        pass
    else:
        raise AssertionError("KDV application UI backend feature was accepted")
    verify_macos_bundle_metadata(
        {
            "package": {
                "metadata": {
                    "bundle": {"bin": {"KatanA": {"name": "KatanA Desktop"}}}
                }
            }
        }
    )
    for invalid in (
        {"path": "../kdv", "version": "=0.5.5"},
        {"git": "https://example.test/kdv", "version": "=0.5.5"},
        "0.5",
    ):
        try:
            parse_requirement(invalid, "kdv")
        except SystemExit:
            continue
        raise AssertionError(f"forbidden dependency requirement was accepted: {invalid!r}")
    assert dependency_names(
        {
            "workspace": {"dependencies": {"katana-document-viewer": "=0.5.5"}},
            "target": {
                "cfg(unix)": {
                    "build-dependencies": {
                        "office-adapter": {"package": "office2pdf", "version": "0.6"}
                    }
                }
            },
        }
    ) == {"katana-document-viewer", "office-adapter", "office2pdf"}
    with tempfile.TemporaryDirectory() as directory:
        first_manifest = Path(directory) / "Cargo.toml"
        second_manifest = Path(directory) / "member.toml"
        first_manifest.write_text(
            '[workspace.dependencies]\nkatana-document-viewer = "=0.5.5"\n',
            encoding="utf-8",
        )
        second_manifest.write_text(
            '[dependencies]\nhidden-kuc = { package = "katana-ui-core", version = "0.3.0" }\n',
            encoding="utf-8",
        )
        assert manifest_dependency_names([first_manifest, second_manifest]) == {
            "katana-document-viewer",
            "hidden-kuc",
            "katana-ui-core",
        }
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        active = root / "openspec/changes" / CHANGE_NAME / "evidence/release-evaluation.json"
        active.parent.mkdir(parents=True)
        active.write_text("{}", encoding="utf-8")
        assert release_evaluation_path(root) == active
        archive = (
            root
            / "openspec/changes/archive/2026-08-25-v0-22-41-document-viewer-defects"
            / "evidence/release-evaluation.json"
        )
        archive.parent.mkdir(parents=True)
        archive.write_text("{}", encoding="utf-8")
        try:
            release_evaluation_path(root)
        except SystemExit:
            pass
        else:
            raise AssertionError("duplicate release evaluation paths were accepted")
        active.unlink()
        assert release_evaluation_path(root) == archive
    verify_release_evaluation(
        {
            "schema_version": 1,
            "target": "v0.22.41",
            "minimum_engine_score": 80,
            "engine_profiles": {
                format_name: {"score": 80} for format_name in REQUIRED_FORMATS
            },
            "integration_score": {
                "maximum": 100,
                "release_required": 100,
                "achieved": 95,
                "categories": {
                    "verified": {"score": 95, "maximum": 100}
                },
            },
        }
    )
    with tempfile.TemporaryDirectory() as directory:
        first = Path(directory) / "first.rs"
        second = Path(directory) / "second.rs"
        first.write_text("TARGET_SIDECAR", encoding="utf-8")
        second.write_text("$targetSidecar $sidecarBak", encoding="utf-8")
        require_markers_across(
            [first, second], ("TARGET_SIDECAR", "$targetSidecar", "$sidecarBak")
        )
    print("OK: multi-format document contract self-test passed.")
