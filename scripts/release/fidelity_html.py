from __future__ import annotations

from pathlib import Path
from typing import Any
from document_fidelity_divergence import DivergenceError
from document_fidelity_divergence import verify_disposition
from fidelity_artifacts import load_contract
from fidelity_comparison import verify_comparison_geometry, verify_contract_identity
from fidelity_geometry import (
    require_finite_number, require_positive_finite_number, require_positive_integer,
)
from fidelity_lifecycle import verify_normal_close_duration
from fidelity_packaging import verify_packaged_record
from fidelity_schema import ORIGINAL_HTML_SHA256, SUPPORTED_TARGETS, fail, require_sha256


def verify_html_comparison(root: Path, value: dict[str, Any], *, collect_divergence: bool = False) -> None:
    input_sha = require_sha256(value.get("fixture_sha256"), "HTML.fixture_sha256")
    comparison = value.get("comparison")
    if not isinstance(comparison, dict):
        fail("HTML comparison is missing")
    verify_html_navigation(comparison.get("navigation"))
    contract = load_contract(root, comparison.get("contract"), "HTML")
    target = value.get("packaged_target")
    if not isinstance(target, str) or target not in SUPPORTED_TARGETS:
        fail("HTML must identify its packaged target")
    run = value.get("packaged_run")
    verify_packaged_record(target, run)
    if run.get("fixture_sha256") != input_sha:
        fail("HTML packaged run input does not match")
    viewport, reference_artifact, measured_artifact = verify_contract_identity(root, contract, comparison, "HTML", input_sha, "chromeHTML", run, target)
    if viewport != {"width": 1280, "height": 900}:
        fail("HTML comparison must use the agreed 1280x900 viewport")
    input_record = comparison.get("input")
    if not isinstance(input_record, dict) or input_record.get("anchor") != "#s15":
        fail("HTML.comparison.input must bind the #s15 anchor")
    if require_sha256(input_record.get("fixture_sha256"), "HTML.comparison.input.fixture_sha256") != input_sha:
        fail("HTML.comparison input fixture identity does not match HTML fixture")
    differences = verify_comparison_geometry(comparison, contract, {"sticky_toc", "main", "visible_section"}, "HTML", reference_artifact, measured_artifact, collect_divergence=collect_divergence)
    if measured_artifact.get("navigation") != comparison.get("navigation"):
        fail("HTML navigation does not match the measured artifact")
    for field in ("active_toc", "visible_section_state"):
        state = comparison.get(field)
        if (not isinstance(state, dict) or set(state) != {"reference", "measured"}
                or not isinstance(state["reference"], str) or not state["reference"]
                or not isinstance(state["measured"], str) or not state["measured"]
                or state["reference"] != "#s15"):
            fail(f"HTML.comparison.{field} must match the reference state")
        if reference_artifact.get(field) != state["reference"] or measured_artifact.get(field) != state["measured"]:
            fail(f"HTML.comparison.{field} does not match the render measurements")
        if state["reference"] != state["measured"]:
            if not collect_divergence:
                fail(f"HTML.comparison.{field} must match the reference state")
            differences.add(field)
    if collect_divergence:
        verify_html_host_actions(measured_artifact.get("host_actions"), input_sha)
        try:
            verify_disposition(comparison.get("disposition"), differences)
        except DivergenceError as error:
            fail(str(error))


def verify_html_host_actions(value: object, input_sha: str) -> None:
    if not isinstance(value, dict) or set(value) != {"scroll", "reload", "dirty_source"}:
        fail("HTML host scope requires scroll, reload and dirty-source measurements")
    for action in ("scroll",):
        record = value[action]
        if not isinstance(record, dict) or set(record) != {
            "input_received", "frame_before", "frame_after", "source_sha256"
        }:
            fail(f"HTML host {action} measurement is incomplete")
        if record["input_received"] is not True:
            fail(f"HTML host {action} input was not received")
        before = require_positive_integer(record["frame_before"], f"HTML host {action}.frame_before")
        after = require_positive_integer(record["frame_after"], f"HTML host {action}.frame_after")
        if after <= before or record["source_sha256"] != input_sha:
            fail(f"HTML host {action} must advance a frame without replacing its source")
    reload = value["reload"]
    if not isinstance(reload, dict) or set(reload) != {
        "input_received", "session_before", "session_after", "frame_after",
        "frame_session", "source_sha256"
    }:
        fail("HTML host reload measurement is incomplete")
    if reload["input_received"] is not True or reload["source_sha256"] != input_sha:
        fail("HTML host reload must receive input and preserve its source")
    before = require_positive_integer(reload["session_before"], "HTML host reload.session_before")
    after = require_positive_integer(reload["session_after"], "HTML host reload.session_after")
    frame_session = require_positive_integer(reload["frame_session"], "HTML host reload.frame_session")
    require_positive_integer(reload["frame_after"], "HTML host reload.frame_after")
    if after <= before or frame_session != after:
        fail("HTML host reload must observe a frame from its new session")
    dirty = value["dirty_source"]
    if not isinstance(dirty, dict) or set(dirty) != {"before_sha256", "after_sha256", "modified_before", "modified_after"}:
        fail("HTML host dirty-source measurement is incomplete")
    before = require_sha256(dirty["before_sha256"], "HTML host dirty_source.before_sha256")
    after = require_sha256(dirty["after_sha256"], "HTML host dirty_source.after_sha256")
    if before != after or dirty["modified_before"] is not True or dirty["modified_after"] is not True:
        fail("HTML host operations must preserve unsaved source and dirty state")


def verify_html_navigation(value: object) -> None:
    if not isinstance(value, dict) or set(value) != {
        "from_fragment", "to_fragment", "frame_before", "frame_after"
    }:
        fail("HTML comparison must record an actual anchor navigation")
    if value["from_fragment"] != "" or value["to_fragment"] != "#s15":
        fail("HTML comparison must navigate from the initial document to #s15")
    before = require_positive_integer(value["frame_before"], "HTML navigation frame_before")
    after = require_positive_integer(value["frame_after"], "HTML navigation frame_after")
    if after <= before:
        fail("HTML navigation must advance the rendered frame")


def verify_html(root: Path, value: object, packaged_targets: dict[str, Any], *, host_scope: bool = False) -> None:
    if not isinstance(value, dict):
        fail("HTML acceptance evidence is missing")
    if value.get("fixture_sha256") != ORIGINAL_HTML_SHA256:
        fail("HTML evidence must identify the supplied original fixture")
    if value.get("runner_mode") != "packaged_main":
        fail("HTML evidence must come from packaged_main, not in_process")
    if value.get("status") != "passed" or value.get("normal_close") is not True:
        fail("HTML evidence must record a passed run with normal close")
    verify_normal_close_duration(value, "HTML")
    first_frame = require_positive_finite_number(value.get("first_frame_ms"), "HTML first_frame_ms")
    if first_frame > 60000:
        fail("HTML first frame must be within 60000 ms")
    require_finite_number(value.get("cpu_percent"), "HTML cpu_percent")
    require_positive_finite_number(value.get("rss_bytes"), "HTML rss_bytes")
    verify_html_comparison(root, value, collect_divergence=host_scope)
    target_artifact = packaged_targets[value["packaged_target"]]
    for field in ("main_path", "sidecar_path", "main_sha256", "sidecar_sha256"):
        if value["packaged_run"][field] != target_artifact[field]:
            fail(f"HTML packaged {field} does not match its target")
