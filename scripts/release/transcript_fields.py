from __future__ import annotations

import re
from document_host_io import fields
from document_host_io import integer
from document_host_io import number
from document_host_io import require


HOST = {"previews", "html_surfaces", "document_surfaces", "frames", "textures", "cache_entries"}
KDV = {"live_document_sessions", "live_spreadsheet_workers", "live_worker_workspaces",
       "retained_artifact_bytes", "cached_page_count", "cached_page_bytes",
       "cached_spreadsheet_cell_count", "cached_spreadsheet_cell_bytes"}
SAMPLE = {"receipt_seq", "receipt_sha256", "stable", "observed_at", "finished_at", "pid",
          "start_identity", "rss_bytes", "physical_footprint_bytes", "host", "kdv", "workers",
          "main_cpu_percent", "kernel_observed_at", "children"}
CHILD = {"pid", "ppid", "start_identity", "role", "member", "executable_sha256", "executable_path_sha256",
         "rss_bytes", "physical_footprint_bytes", "cpu_percent", "observed_at"}
CASE = {"cycle", "kind", "format", "input_sha256", "uri_sha256", "generation", "adapter_instance_id", "open_seq", "close_seq",
        "open_started_at", "ready_at", "ready_ms", "close_started_at", "closed_at", "close_ms",
        "open_receipt_sha256", "close_receipt_sha256", "selected_sample", "first_frame_disposition", "render_observation"}
TRANSCRIPT = {"schema", "provenance", "run_id", "target", "pid", "start_identity", "main_sha256",
              "sidecar_sha256", "input_sha256", "html_sha256", "cold_observed_at", "cold_sample",
              "samples", "cases", "operations", "quit_started_at", "exit_observed_at", "exit_code",
              "raw_artifacts", "settings", "producer_sha256"}
TRANSCRIPT.add("post_exit_processes")
TRANSCRIPT.add("heartbeat_observations")
TRANSCRIPT.add("launch")
SETTINGS = {"debug", "readonly_recorder", "malloc_inspector", "vmmap_inspector", "heap_inspector",
            "isolation", "clean_machine", "protections_disabled", "personal_profile_changed",
            "terms_scope"}


def resources(value: dict, *, idle: bool) -> None:
    for label, expected in (("host", HOST), ("kdv", KDV)):
        counts = fields(value[label], expected, label)
        for key, count in counts.items():
            integer(count, f"{label}.{key}")
            require(not idle or count == 0, f"resources not released: {label}.{key}")
    integer(value["workers"], "workers")
    require(not idle or value["workers"] == 0, "document worker retained")
    require(not idle or value["children"] == [], "OS-owned child remains after close")


def settings(value: object) -> None:
    record = fields(value, SETTINGS, "settings")
    require(type(record["debug"]) is bool, "DEBUG must record its actual boolean value")
    require(record["readonly_recorder"] is True, "readonly recorder required")
    require(all(record[key] is False for key in ("malloc_inspector", "vmmap_inspector", "heap_inspector",
                                                "protections_disabled", "personal_profile_changed")),
            "inspector/protection/profile configuration differs from approved QA")
    require(record["isolation"] == "isolated_profile", "isolated profile required")
    require(record["clean_machine"] in (False, None), "isolated profile is not a clean machine")
    require(record["terms_scope"] == "this_isolated_run_only", "Terms approval cannot be copied")


def loaded_source(value: object) -> dict:
    record = fields(value, {"preview_input_fnv1a64", "last_imported_disk_fnv1a64", "document_revision", "saved_revision",
                            "dirty", "is_reference"}, "actual loaded source")
    for key in ("preview_input_fnv1a64", "last_imported_disk_fnv1a64"):
        require(isinstance(record[key], str) and re.fullmatch(r"[0-9a-f]{16}", record[key]) is not None,
                "loaded source must retain exact FNV64 labels, not a fabricated SHA")
    integer(record["document_revision"], "document revision")
    integer(record["saved_revision"], "saved revision")
    require(type(record["dirty"]) is bool and record["is_reference"] is False, "actual editable source state required")
    require(record["dirty"] == (record["document_revision"] != record["saved_revision"]), "dirty/revision state differs")
    return record


def rendered_input(value: object, fmt: str, input_sha: str) -> None:
    if fmt == "html":
        record = fields(value, {"kind", "loaded_source", "input_fnv1a64", "frame_generation", "viewport_width",
                                "viewport_height", "content_height", "scroll_y"}, "actual opened HTML input/frame")
        state = loaded_source(record["loaded_source"])
        require(record["kind"] == "html" and state["dirty"] is False
                and state["preview_input_fnv1a64"] == state["last_imported_disk_fnv1a64"] == record["input_fnv1a64"],
                "opened HTML source differs from actual supplied input bytes")
        integer(record["frame_generation"], "actual HTML frame generation", minimum=1)
        for key in ("viewport_width", "viewport_height", "content_height"):
            require(number(record[key], "actual HTML "+key) > 0, "HTML frame geometry missing")
        number(record["scroll_y"], "actual HTML scroll")
    else:
        record = fields(value, {"kind", "source_revision", "idle", "frame"}, "actual opened Office input/frame")
        require(record["kind"] == "office" and record["source_revision"] == "sha256:"+input_sha and record["idle"] is True,
                "opened Office source revision differs from actual supplied input bytes")
        frame = fields(record["frame"], {"format", "active_index", "item_count", "surface_kind"}, "actual opened Office frame")
        require(frame["format"] == fmt and frame["surface_kind"] == ("Grid" if fmt == "xlsx" else "Page"), "opened Office frame kind differs")
        require(integer(frame["active_index"], "actual opened index") < integer(frame["item_count"], "actual item count", minimum=1),
                "opened Office frame index out of range")
