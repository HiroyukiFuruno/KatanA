from __future__ import annotations

from pathlib import Path
from typing import Any
from fidelity_artifacts import load_artifact, verify_render_artifact, verify_render_run
from fidelity_geometry import require_finite_number, require_rect, require_same_rect, require_viewport
from fidelity_schema import fail, require_sha256, sha256_bytes


def verify_contract_identity(root: Path, contract: dict[str, Any], comparison: dict[str, Any], name: str, input_sha: str, renderer: str, run: dict[str, Any], target: str) -> tuple[dict[str, float], dict[str, Any], dict[str, Any]]:
    if require_sha256(comparison.get("contract_sha256"), f"{name}.contract_sha256") != contract["_raw_sha256"]:
        fail(f"{name} contract SHA-256 is stale")
    if require_sha256(contract.get("input_sha256"), f"{name}.contract.input_sha256") != input_sha:
        fail(f"{name} contract input identity does not match the fixture")
    if contract.get("reference_renderer") != renderer:
        fail(f"{name} contract renderer is invalid")
    reference_raw, reference_artifact = load_artifact(root, contract.get("reference_artifact"), f"{name}.reference")
    reference_sha = sha256_bytes(reference_raw)
    if reference_sha != require_sha256(contract.get("reference_sha256"), f"{name}.contract.reference_sha256"):
        fail(f"{name} reference artifact SHA-256 does not match the contract")
    if require_sha256(comparison.get("reference_sha256"), f"{name}.reference_sha256") != reference_sha:
        fail(f"{name} reference identity does not match the contract")
    measured_raw, measured_artifact = load_artifact(root, comparison.get("measured_artifact"), f"{name}.measured")
    if require_sha256(comparison.get("measured_sha256"), f"{name}.measured_sha256") != sha256_bytes(measured_raw):
        fail(f"{name} measured artifact SHA-256 is stale or forged")
    verify_render_artifact(root, reference_artifact, f"{name}.reference")
    verify_render_artifact(root, measured_artifact, f"{name}.measured")
    if reference_artifact.get("producer_mode") != renderer or measured_artifact.get("producer_mode") != "packaged_main":
        fail(f"{name} artifact producers do not match the independent reference and packaged main")
    verify_render_run(measured_artifact, comparison, run, target, name)
    if comparison.get("producer_mode") != "packaged_main":
        fail(f"{name} measured receipt must come from packaged_main")
    viewports = comparison.get("viewports")
    if not isinstance(viewports, dict) or set(viewports) != {"reference", "measured"}:
        fail(f"{name}.viewports must contain reference and measured")
    expected_viewport = require_viewport(contract.get("viewport"), f"{name}.contract.viewport")
    for side in ("reference", "measured"):
        if require_viewport(viewports.get(side), f"{name}.viewports.{side}") != expected_viewport:
            fail(f"{name}.viewports.{side} does not match the contract")
    for artifact in (reference_artifact, measured_artifact):
        if require_viewport(artifact.get("viewport"), f"{name}.artifact.viewport") != expected_viewport:
            fail(f"{name} artifact viewport does not match the contract")
    if reference_artifact.get("input_sha256") != input_sha or measured_artifact.get("input_sha256") != input_sha:
        fail(f"{name} artifact input identity does not match the fixture")
    return expected_viewport, reference_artifact, measured_artifact


def verify_comparison_geometry(comparison: dict[str, Any], contract: dict[str, Any], names: set[str], name: str, reference_artifact: dict[str, Any], measured_artifact: dict[str, Any], *, collect_divergence: bool = False) -> set[str]:
    differences: set[str] = set()
    geometry = comparison.get("geometry")
    contract_geometry = contract.get("geometry")
    if not isinstance(geometry, dict) or set(geometry) != names:
        fail(f"{name}.geometry must contain every required target exactly once")
    if not isinstance(contract_geometry, dict) or not contract_geometry or set(contract_geometry) != names:
        fail(f"{name}.contract.geometry must contain every required target exactly once")
    for target in names:
        receipt = geometry[target]
        expected = contract_geometry[target]
        if not isinstance(receipt, dict) or set(receipt) != {"reference", "measured"}:
            fail(f"{name}.geometry.{target} must contain reference and measured only")
        if not isinstance(expected, dict) or set(expected) != {"reference", "tolerance"}:
            fail(f"{name}.contract.geometry.{target} is invalid")
        reference = require_rect(receipt["reference"], f"{name}.geometry.{target}.reference")
        measured = require_rect(receipt["measured"], f"{name}.geometry.{target}.measured")
        contract_reference = require_rect(expected["reference"], f"{name}.contract.geometry.{target}.reference")
        require_same_rect(reference, contract_reference, f"{name}.geometry.{target}.reference")
        reference_geometry = reference_artifact.get("geometry")
        measured_geometry = measured_artifact.get("geometry")
        if not isinstance(reference_geometry, dict) or not isinstance(measured_geometry, dict):
            fail(f"{name} artifact geometry must be an object")
        artifact_reference = reference_geometry.get(target)
        artifact_measured = measured_geometry.get(target)
        require_same_rect(reference, require_rect(artifact_reference, f"{name}.reference_artifact.geometry.{target}"), f"{name}.geometry.{target}.reference")
        require_same_rect(measured, require_rect(artifact_measured, f"{name}.measured_artifact.geometry.{target}"), f"{name}.geometry.{target}.measured")
        tolerance = require_finite_number(expected["tolerance"], f"{name}.contract.geometry.{target}.tolerance")
        delta = max(abs(measured[field] - reference[field]) for field in ("x", "y", "width", "height"))
        if delta > tolerance:
            if not collect_divergence:
                fail(f"{name}.geometry.{target} exceeds the contract tolerance")
            differences.add(f"geometry.{target}")
    return differences
