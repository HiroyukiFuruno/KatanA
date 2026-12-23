from __future__ import annotations

import subprocess
import sys
from pathlib import Path
from document_format_policy import CHANGE_NAME, REQUIRED_FORMATS, TARGET_VERSION, fail
from document_markers import require_markers


def verify_release_evaluation(value: object) -> None:
    if not isinstance(value, dict):
        fail("release evaluation must be a JSON object")
    if value.get("schema_version") != 1 or value.get("target") != f"v{TARGET_VERSION}":
        fail("release evaluation schema or target is invalid")
    minimum = value.get("minimum_engine_score")
    profiles = value.get("engine_profiles")
    if not isinstance(minimum, int) or not isinstance(profiles, dict):
        fail("release evaluation engine score contract is invalid")
    if set(profiles) != set(REQUIRED_FORMATS):
        fail("release evaluation must score exactly PDF, DOCX, XLSX, and PPTX")
    for format_name, profile in profiles.items():
        if not isinstance(profile, dict) or not isinstance(profile.get("score"), int):
            fail(f"release evaluation score is missing for {format_name}")
        if profile["score"] < minimum:
            fail(f"release evaluation score for {format_name} is below {minimum}")

    integration = value.get("integration_score")
    if not isinstance(integration, dict):
        fail("release evaluation integration score is missing")
    categories = integration.get("categories")
    if not isinstance(categories, dict) or not categories:
        fail("release evaluation categories are missing")
    achieved = sum(
        category.get("score", -1)
        for category in categories.values()
        if isinstance(category, dict)
    )
    maximum = sum(
        category.get("maximum", -1)
        for category in categories.values()
        if isinstance(category, dict)
    )
    if achieved != integration.get("achieved") or maximum != integration.get("maximum"):
        fail("release evaluation category totals do not match the declared score")
    if achieved < 95 or maximum != 100 or integration.get("release_required") != 100:
        fail("release evaluation must retain the 95-point local and 100-point release gates")


def verify_external_hyperlink_fixture(root: Path) -> None:
    generator = root / "scripts/screenshot/generate_external_hyperlink_pptx.py"
    require_markers(
        generator,
        (
            "HYPERLINK_RELATIONSHIP_TYPE",
            "EXTERNAL_HYPERLINK_RELATIONSHIP",
            "TargetMode",
            "example.invalid/katana-external-hyperlink",
            "fixture generator modified its source PPTX",
        ),
    )
    completed = subprocess.run(
        [sys.executable, str(generator), "--self-test"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        fail(
            "external hyperlink PPTX fixture self-test failed: "
            + completed.stderr.strip()
        )


def release_evaluation_path(root: Path) -> Path:
    active = root / "openspec/changes" / CHANGE_NAME / "evidence/release-evaluation.json"
    archived = sorted(
        (root / "openspec/changes/archive").glob(
            f"*-{CHANGE_NAME}/evidence/release-evaluation.json"
        )
    )
    candidates = [path for path in [active, *archived] if path.is_file()]
    if len(candidates) != 1:
        fail(
            "release evaluation must exist exactly once in the active change or its archive; "
            f"found {len(candidates)}"
        )
    return candidates[0]
