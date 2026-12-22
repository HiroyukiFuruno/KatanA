#!/usr/bin/env python3
"""Validate machine-readable v0.22.42 document acceptance evidence."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path
from fidelity_artifacts import (
    load_artifact, load_artifact_bytes, load_contract, require_tracked_contract,
    verify_png_decode, verify_render_artifact, verify_render_run,
)
from fidelity_comparison import verify_comparison_geometry, verify_contract_identity
from fidelity_cycles import (
    verify_cycle_artifact_identity, verify_cycle_entries, verify_cycle_entry,
    verify_cycle_generations, verify_cycle_measurements, verify_cycle_records,
    verify_cycle_snapshot, verify_resource_cycle,
)
from fidelity_geometry import (
    require_finite_number, require_positive_finite_number, require_positive_integer,
    require_rect, require_same_rect, require_viewport,
)
from fidelity_html import (
    verify_html, verify_html_comparison, verify_html_host_actions, verify_html_navigation,
)
from fidelity_lifecycle import require_canonical_path, verify_normal_close_duration
from fidelity_office import verify_office, verify_office_fidelity
from fidelity_packaging import verify_packaged, verify_packaged_record
from fidelity_repository import git_environment, lock_packages, source_paths, source_tree_sha256
from fidelity_schema import (
    AcceptanceEvidenceError, CRATES_IO_SOURCE, EVIDENCE_RELATIVE, EXCLUDED_PARTS,
    MAX_COLD_PHYSICAL_FOOTPRINT_DELTA_BYTES, MAX_COLD_RSS_DELTA_BYTES, MAX_NORMAL_CLOSE_MS,
    MAX_WARM_PHYSICAL_FOOTPRINT_DELTA_BYTES, MAX_WARM_STEADY_DELTA_BYTES,
    ORIGINAL_HTML_SHA256, RENDERER_PACKAGES, SHA256, SHA256_PATTERN, SOURCE_ROOTS,
    SUPPLIED_OFFICE_FIXTURES, SUPPORTED_TARGETS, TARGET, fail, require_sha256, sha256_bytes,
)


def verify(root: Path, evidence_path: Path | None = None, *, scope: str = "strict", phase: str = "prepublish") -> None:
    if scope not in {"strict", "katana-host"}:
        fail("unknown acceptance scope")
    if scope == "katana-host":
        from document_host_acceptance import verify as verify_host
        from document_host_io import HostEvidenceError
        try:
            verify_host(root, evidence_path, phase=phase)
        except HostEvidenceError as error:
            fail(str(error))
        return
    if phase != "prepublish":
        fail("strict legacy acceptance does not use host publication phases")
    evidence_path = evidence_path or root / EVIDENCE_RELATIVE
    if not evidence_path.is_file():
        fail(f"acceptance evidence is required: {evidence_path}")
    try:
        evidence = json.loads(evidence_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        fail(f"acceptance evidence is not valid JSON: {error}")
    if (
        not isinstance(evidence, dict)
        or not isinstance(evidence.get("schema_version"), int)
        or isinstance(evidence.get("schema_version"), bool)
        or evidence.get("schema_version") != 1
        or evidence.get("target") != TARGET
    ):
        fail("acceptance evidence schema or target is invalid")
    if evidence.get("runner_mode") != "packaged_main":
        fail("acceptance evidence runner_mode must be packaged_main")
    if evidence.get("published_registry_graph") is not True:
        fail("acceptance evidence must use the published registry graph")
    lock_path = root / "Cargo.lock"
    expected_lock_sha = sha256_bytes(lock_path.read_bytes()) if lock_path.is_file() else ""
    if require_sha256(evidence.get("cargo_lock_sha256"), "cargo_lock_sha256") != expected_lock_sha:
        fail("acceptance evidence Cargo.lock hash is stale")
    if require_sha256(evidence.get("source_tree_sha256"), "source_tree_sha256") != source_tree_sha256(root):
        fail("acceptance evidence source tree hash is stale")
    packages = lock_packages(root)
    declared = evidence.get("published_dependencies")
    if not isinstance(declared, dict) or set(declared) != RENDERER_PACKAGES:
        fail("acceptance evidence must declare KDV, KRR, and KUC")
    for name, package in packages.items():
        record = declared[name]
        if not isinstance(record, dict) or record.get("version") != package["version"] or record.get("source") != CRATES_IO_SOURCE:
            fail(f"published dependency evidence does not match Cargo.lock for {name}")
    verify_packaged(evidence.get("packaged_targets"))
    verify_html(root, evidence.get("html"), evidence["packaged_targets"], host_scope=scope == "katana-host")
    verify_office(
        root,
        evidence.get("office_fixtures"),
        evidence["packaged_targets"],
        host_scope=scope == "katana-host",
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--evidence", type=Path)
    parser.add_argument("--scope", choices=("strict", "katana-host"), default="strict")
    parser.add_argument("--phase", choices=("prepublish", "postpublication"), default="prepublish")
    args = parser.parse_args()
    try:
        verify(args.root.resolve(), args.evidence.resolve() if args.evidence else None, scope=args.scope, phase=args.phase)
    except (AcceptanceEvidenceError, OSError) as error:
        print(f"ERROR: document acceptance evidence: {error}", file=sys.stderr)
        return 1
    print(f"OK: v0.22.42 {args.scope} acceptance evidence is current; known upstream divergence is not a fidelity pass.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
