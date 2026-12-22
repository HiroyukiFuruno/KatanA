from __future__ import annotations

from pathlib import Path
from typing import Any
from document_fidelity_divergence import DivergenceError
from document_fidelity_divergence import verify_pptx_first_frame_disposition
from fidelity_artifacts import load_contract
from fidelity_comparison import verify_comparison_geometry, verify_contract_identity
from fidelity_cycles import verify_resource_cycle
from fidelity_geometry import require_positive_finite_number, require_positive_integer
from fidelity_packaging import verify_packaged_record
from fidelity_schema import SUPPLIED_OFFICE_FIXTURES, SUPPORTED_TARGETS, fail, require_sha256


def verify_office_fidelity(root: Path, record: dict[str, Any], index: int, input_sha: str) -> None:
    fidelity = record.get("fidelity")
    name = f"Office fixture {index}.fidelity"
    if not isinstance(fidelity, dict):
        fail(f"{name} comparison is missing")
    contract = load_contract(root, fidelity.get("contract"), name)
    packaged_run = record.get("packaged_run")
    if not isinstance(packaged_run, dict) or fidelity.get("run_id") != packaged_run.get("run_id"):
        fail(f"{name}.run_id must bind the packaged run")
    _, reference_artifact, measured_artifact = verify_contract_identity(root, contract, fidelity, name, input_sha, "sourceOffice", packaged_run, record["packaged_target"])
    missing = fidelity.get("missing_elements")
    if not isinstance(missing, dict) or set(missing) != {"count"}:
        fail(f"{name}.missing_elements must contain count only")
    count = missing.get("count")
    if not isinstance(count, int) or isinstance(count, bool) or count < 0:
        fail(f"{name}.missing_elements.count must be a non-negative integer")
    tolerance_value = contract.get("missing_elements_tolerance")
    if not isinstance(tolerance_value, int) or isinstance(tolerance_value, bool) or tolerance_value < 0:
        fail(f"{name}.contract.missing_elements_tolerance must be a non-negative integer")
    if count > tolerance_value:
        fail(f"{name} missing element count exceeds the contract tolerance")
    if measured_artifact.get("missing_elements") != missing:
        fail(f"{name} missing elements do not match the measured artifact")
    geometry = contract.get("geometry")
    if not isinstance(geometry, dict) or not geometry:
        fail(f"{name}.contract.geometry must contain named reference elements")
    if any(not key or key != key.strip() for key in geometry):
        fail(f"{name}.contract.geometry names must be non-empty and normalized")
    geometry_names = set(geometry)
    verify_comparison_geometry(fidelity, contract, geometry_names, name, reference_artifact, measured_artifact)


def verify_office(
    root: Path,
    value: object,
    packaged_targets: dict[str, Any],
    *,
    host_scope: bool = False,
) -> None:
    if not isinstance(value, list) or len(value) < len(SUPPLIED_OFFICE_FIXTURES):
        fail("Office evidence must contain every supplied fixture result")
    run_ids: set[str] = set()
    for index, record in enumerate(value):
        if not isinstance(record, dict) or record.get("status") != "passed":
            fail(f"Office fixture {index} is not passed")
        format_name = record.get("format")
        if format_name not in {"docx", "xlsx", "pptx"}:
            fail(f"Office fixture {index} has an invalid format")
        input_sha = require_sha256(record.get("input_sha256"), f"Office fixture {index}.input_sha256")
        first_frame = require_positive_finite_number(record.get("first_frame_ms"), f"Office fixture {index}.first_frame_ms")
        if first_frame > 15000:
            if format_name != "pptx" or not host_scope:
                fail(f"Office fixture {index} first frame must be within 15000 ms")
            try:
                verify_pptx_first_frame_disposition(record.get("first_frame_disposition"), first_frame)
            except DivergenceError as error:
                fail(str(error))
        elif "first_frame_disposition" in record:
            fail(f"Office fixture {index} must not declare a first-frame miss at or below 15000 ms")
        require_positive_integer(record.get("item_count"), f"Office fixture {index}.item_count")
        if record.get("release_worker") is not True:
            fail(f"Office fixture {index} must use the release worker")
        target = record.get("packaged_target")
        if not isinstance(target, str) or target not in SUPPORTED_TARGETS:
            fail(f"Office fixture {index} must identify its packaged target")
        run = record.get("packaged_run")
        verify_packaged_record(target, run)
        run_id = run.get("run_id")
        if not isinstance(run_id, str) or not run_id or run_id != run_id.strip() or run_id in run_ids:
            fail(f"Office fixture {index} must have a distinct packaged run ID")
        run_ids.add(run_id)
        if require_sha256(run.get("fixture_sha256"), f"Office fixture {index}.packaged_run.fixture_sha256") != input_sha:
            fail(f"Office fixture {index} packaged run input does not match")
        artifact = packaged_targets[target]
        for field in ("main_path", "sidecar_path"):
            if run[field] != artifact[field]:
                fail(f"Office fixture {index} packaged {field} does not match its target")
        for field in ("main_sha256", "sidecar_sha256"):
            if run[field].lower() != artifact[field].lower():
                fail(f"Office fixture {index} packaged {field} does not match its target")
        verify_resource_cycle(root, run, target, input_sha, f"Office fixture {index}")
        cold_rss = require_positive_integer(run.get("cold_rss_bytes"), f"Office fixture {index}.cold_rss_bytes")
        after_close_rss = require_positive_integer(run.get("after_close_rss_bytes"), f"Office fixture {index}.after_close_rss_bytes")
        if after_close_rss - cold_rss > 196608 * 1024:
            fail(f"Office fixture {index} close RSS increase exceeds 196608 KiB")
        if input_sha in SUPPLIED_OFFICE_FIXTURES and format_name != SUPPLIED_OFFICE_FIXTURES[input_sha]:
            fail(f"Office fixture {index} format does not match its supplied input hash")
        verify_office_fidelity(root, record, index, input_sha)
    input_hashes = [record["input_sha256"].lower() for record in value]
    if len(set(input_hashes)) != len(input_hashes):
        fail("Office evidence must contain distinct input fixture hashes")
    if not set(SUPPLIED_OFFICE_FIXTURES).issubset(input_hashes):
        fail("Office evidence must include every supplied fixture hash")
    formats = {record["format"] for record in value}
    if not {"docx", "xlsx", "pptx"}.issubset(formats):
        fail("Office evidence must include DOCX, XLSX, and PPTX fixtures")
