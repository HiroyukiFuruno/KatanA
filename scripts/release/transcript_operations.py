from __future__ import annotations

from document_host_io import fields
from document_host_io import integer
from document_host_io import moment
from document_host_io import number
from document_host_io import require
from document_host_io import sha
from transcript_fields import loaded_source


def operation(value: object, transcript: dict, used: set[tuple[str, int | None, int]]) -> None:
    record = fields(value, {"name", "kind", "input_sha256", "pid", "run_id", "start_identity",
                            "uri_sha256", "generation", "adapter_instance_id", "seq_before", "seq_after", "started_at",
                            "completed_at", "before", "after", "raw_sha256"}, "operation")
    for key in ("pid", "run_id", "start_identity"):
        require(record[key] == transcript[key], f"operation {key} differs from run")
    require(record["kind"] in {"html", "office"}, "invalid operation kind")
    expected_input = transcript["html_sha256" if record["kind"] == "html" else "input_sha256"]
    require(record["input_sha256"] == expected_input, "operation input differs from run")
    uri = sha(record["uri_sha256"], "operation URI")
    generation = integer(record["generation"], "operation generation", minimum=1)
    adapter = record["adapter_instance_id"]
    if record["kind"] == "html":
        integer(adapter, "actual HTML adapter instance", minimum=1)
    else:
        require(adapter is None, "Office must not invent an HTML adapter identity")
    require((uri, adapter, generation) in used, "operation is not bound to an opened generation")
    before_seq = integer(record["seq_before"], "operation before seq", minimum=1)
    after_seq = integer(record["seq_after"], "operation after seq", minimum=1)
    require(after_seq > before_seq or (record["name"] == "single_item" and after_seq == before_seq),
            "operation did not advance completed frame")
    started = moment(record["started_at"], "operation started")
    completed = moment(record["completed_at"], "operation completed")
    require(started <= completed, "operation time reversed")
    case = next((item for item in transcript["cases"] if item["uri_sha256"] == uri
                 and item["generation"] == generation and item["adapter_instance_id"] == adapter), None)
    require(case is not None and case["open_seq"] <= before_seq <= after_seq < case["close_seq"],
            "operation sequence outside opened generation")
    require(moment(case["ready_at"], "ready") <= started <= completed <= moment(case["close_started_at"], "close"),
            "operation outside open document interval")
    sha(record["raw_sha256"], "operation private raw digest")
    before, after, name = record["before"], record["after"], record["name"]
    require(isinstance(before, dict) and isinstance(after, dict), "operation observations required")
    if name == "scroll" and record["kind"] == "html":
        for item in (before, after):
            fields(item, {"scroll_y", "frame_generation", "session", "saved_input_sha256", "loaded_source"}, name)
            number(item["scroll_y"], "scroll y")
            integer(item["frame_generation"], "scroll frame", minimum=1)
            integer(item["session"], "scroll session", minimum=1)
            require(item["saved_input_sha256"] == expected_input, "scroll changed source")
            loaded_source(item["loaded_source"])
        require(after["scroll_y"] > before["scroll_y"] and after["frame_generation"] > before["frame_generation"]
                and after["session"] == before["session"] and after["loaded_source"] == before["loaded_source"],
                "scroll did not reach a newer frame while preserving source")
    elif name == "reload" and record["kind"] == "html":
        # session/frame_sessionはKatanAのrenderer epochと実frame受理時epochを表し、上流IDではない。
        for item in (before, after):
            fields(item, {"session", "frame_session", "frame_generation", "saved_input_sha256", "loaded_source"}, name)
            for key in ("session", "frame_session", "frame_generation"):
                integer(item[key], key, minimum=1)
            require(item["saved_input_sha256"] == expected_input, "reload changed source")
            loaded_source(item["loaded_source"])
        require(after["session"] > before["session"] and after["frame_session"] == after["session"]
                and after["loaded_source"] == before["loaded_source"],
                "reload reused the old renderer session/frame")
    elif name == "dirty_source" and record["kind"] == "html":
        for item in (before, after):
            fields(item, {"loaded_source", "saved_input_sha256"}, name)
            state = loaded_source(item["loaded_source"])
            require(state["dirty"] is True and item["saved_input_sha256"] == expected_input,
                    "dirty source state/saved input lost")
        require(before == after, "unsaved source revision/content identity was discarded")
    elif name in {"sheet", "page", "slide", "single_item"} and record["kind"] == "office":
        for item in (before, after):
            fields(item, {"source_revision", "idle", "frame", "reason"}, name)
            require(item["source_revision"] == "sha256:"+expected_input and item["idle"] is True,
                    "Office source/revision is not the actual idle input")
            frame = fields(item["frame"], {"format", "active_index", "item_count", "surface_kind"}, "actual Office frame")
            require(frame["format"] == case["format"] and frame["surface_kind"] == ("Grid" if case["format"] == "xlsx" else "Page"),
                    "actual Office frame kind differs")
            integer(frame["item_count"], "navigation count", minimum=1)
            integer(frame["active_index"], "navigation index")
            require(frame["active_index"] < frame["item_count"], "navigation index out of range")
        require(before["frame"]["item_count"] == after["frame"]["item_count"], "Office item count changed")
        if name == "single_item":
            require(before == after and before["frame"]["item_count"] == 1 and before["frame"]["active_index"] == 0
                    and before["reason"] == "single_item", "single-item reason cannot hide a multi-item navigation failure")
        else:
            require(before["frame"]["item_count"] > 1 and before["frame"]["active_index"] != after["frame"]["active_index"]
                    and before["reason"] is None and after["reason"] is None, "document navigation not observed")
    else:
        require(False, "unknown operation cannot be deferred as upstream")
