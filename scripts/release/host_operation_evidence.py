from __future__ import annotations

import hashlib
from pathlib import Path
from urllib.parse import unquote
from urllib.parse import urlsplit
from document_host_io import decode
from document_host_io import digest
from document_host_io import fields
from document_host_io import integer
from document_host_io import legacy
from document_host_io import read
from document_host_io import require
from document_host_io import sha
from document_host_transcript import HOST
from document_host_transcript import KDV


class PrivateRun:
    def __init__(self, directory: Path):
        require(directory.is_absolute() and directory.is_dir() and not directory.is_symlink(), "actual private run directory required")
        self.directory = directory
        self.inventory: set[str] = set()

    def raw(self, name: str) -> bytes:
        path = self.directory / name
        require(path.resolve().is_relative_to(self.directory.resolve()), "private run path escapes directory")
        for part in path.relative_to(self.directory).parts:
            require(part not in {".", ".."}, "private run traversal")
        data = read(path)
        self.inventory.add(digest(data))
        return data

    def json(self, name: str) -> object:
        return decode(self.raw(name))


def input_digest(path: Path) -> str:
    require(path.is_absolute() and path.is_file() and not path.is_symlink(), "private original input must be a regular absolute file")
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def receipt(run: PrivateRun, name: str, pid: int) -> tuple[dict, str]:
    raw = run.raw(name)
    record = decode(raw)
    require(isinstance(record, dict) and record.get("schema") == "katana-completed-frame-resource-receipt-v1"
            and record.get("pid") == pid and record.get("run_id") == run.directory.name, "actual receipt run/PID/schema differs")
    integer(record.get("seq"), "receipt seq", minimum=1)
    fields(record.get("host"), HOST, "raw host resources")
    fields(record.get("kdv"), KDV, "raw KDV resources")
    return record, digest(raw)


def opened_identity(record: dict, kind: str, expected_input: Path, expected_sha: str) -> tuple[str, int, int | None, dict]:
    observations = record.get("html_observations" if kind == "html" else "document_surfaces")
    other = record.get("document_surfaces" if kind == "html" else "html_observations")
    require(isinstance(observations, list) and len(observations) == 1 and other == [], "one actual document surface required")
    item = observations[0]
    require(isinstance(item, dict), "actual surface observation required")
    uri = item.get("source_uri" if kind == "html" else "uri")
    require(isinstance(uri, str), "actual source URI required")
    parsed = urlsplit(uri)
    require(parsed.scheme == "file" and parsed.netloc in {"", "localhost"}
            and Path(unquote(parsed.path)) == expected_input, "actual source URI differs from selected original")
    generation = item.get("katana_renderer_session_epoch" if kind == "html" else "generation")
    adapter = integer(item.get("katana_adapter_instance_id"), "actual HTML adapter", minimum=1) if kind == "html" else None
    require(integer(record["host"]["frames"], "actual opened host frames", minimum=1) > 0, "opened receipt has no rendered host frame")
    if kind == "html":
        require(integer(item.get("katana_frame_renderer_session_epoch"), "actual opened frame renderer epoch", minimum=1)
                == integer(generation, "actual HTML renderer epoch", minimum=1),
                "opened HTML frame renderer epoch differs from actual session")
        state = item.get("loaded_source")
        fnv = input_fnv(expected_input)
        require(isinstance(state, dict) and state.get("preview_input_fnv1a64") == state.get("last_imported_disk_fnv1a64") == fnv,
                "opened HTML loaded source differs from actual original bytes")
        rendered = {"kind": "html", "loaded_source": state, "input_fnv1a64": fnv,
                    **{key: item[key] for key in ("frame_generation", "viewport_width", "viewport_height", "content_height", "scroll_y")}}
        fmt = "html"
    else:
        measured = record.get("document_observations")
        matches = [value for value in measured if value.get("uri") == uri and value.get("generation") == generation] if isinstance(measured, list) else []
        require(len(matches) == 1, "opened Office actual loaded-source/frame observation missing")
        observed = matches[0]
        require(observed.get("source_revision") == "sha256:"+expected_sha, "opened Office loaded revision differs from actual supplied bytes")
        rendered = {"kind": "office", **{key: observed[key] for key in ("source_revision", "idle", "frame")}}
        fmt = legacy().SUPPLIED_OFFICE_FIXTURES.get(expected_sha)
    from document_host_transcript import rendered_input
    rendered_input(rendered, fmt, expected_sha)
    return digest(uri.encode()), integer(generation, "actual generation", minimum=1), adapter, rendered


def input_fnv(path: Path) -> str:
    value = 14695981039346656037
    with path.open("rb") as handle:
        while block := handle.read(1024*1024):
            for byte in block:
                value = ((value ^ byte) * 1099511628211) & ((1 << 64)-1)
    return f"{value:016x}"


def operation(run: PrivateRun, filename: str, pid: int, start: str, inputs: dict[str, str], cases: list[dict], html_fnv: str) -> dict:
    packet = run.json(filename)
    fields(packet, {"schema", "name", "kind", "input_sha256", "pid", "run_id", "start_identity", "uri_sha256",
                    "generation", "adapter_instance_id", "seq_before", "seq_after", "started_at", "completed_at", "before", "after",
                    "before_receipt", "after_receipt", "observation_artifacts"}, "actual operation packet")
    require(packet["schema"] == "katana-host-operation-observation-v1" and packet["pid"] == pid
            and packet["run_id"] == run.directory.name and packet["start_identity"] == start, "operation actual process differs")
    require(packet["kind"] in inputs and packet["input_sha256"] == inputs[packet["kind"]], "operation input differs")
    before, _ = receipt(run, packet["before_receipt"], pid)
    after, _ = receipt(run, packet["after_receipt"], pid)
    require(before["seq"] == packet["seq_before"] and after["seq"] == packet["seq_after"], "operation frame receipts differ")
    # WHY: 本文やAX全文はprivateで実読し、public出力へは内容でなく検査済digestだけを残す。
    require(isinstance(packet["observation_artifacts"], list) and packet["observation_artifacts"], "actual operation raw observations required")
    for item in packet["observation_artifacts"]:
        fields(item, {"path", "sha256"}, "operation private observation")
        require(digest(run.raw(item["path"])) == sha(item["sha256"], "operation raw observation"), "operation raw digest changed")
    result = {key: packet[key] for key in packet if key not in {"schema", "before_receipt", "after_receipt", "observation_artifacts"}}
    result["raw_sha256"] = digest(run.raw(filename))
    from document_host_transcript import operation as verify_operation
    verify_operation(result, {"pid": pid, "run_id": run.directory.name, "start_identity": start,
                              "input_sha256": inputs["office"], "html_sha256": inputs["html"], "cases": cases},
                     {(case["uri_sha256"], case["adapter_instance_id"], case["generation"]) for case in cases})
    if packet["kind"] == "html":
        for raw_receipt, observation in ((before, packet["before"]), (after, packet["after"])):
            items = raw_receipt.get("html_observations")
            require(isinstance(items, list) and len(items) == 1, "operation HTML frame missing")
            item = items[0]
            require(digest(item["source_uri"].encode()) == packet["uri_sha256"]
                    and item["katana_adapter_instance_id"] == packet["adapter_instance_id"]
                    and item.get("loaded_source") == observation["loaded_source"], "operation source differs from actual loaded document")
            require(observation["loaded_source"]["last_imported_disk_fnv1a64"] == html_fnv,
                    "actual loaded source does not bind the original file bytes")
            if packet["name"] in {"scroll", "reload"}:
                require(item["katana_renderer_session_epoch"] == observation["session"]
                        and item["frame_generation"] == observation["frame_generation"], "operation observations differ from actual frame")
            if packet["name"] == "reload":
                # frame_sessionは上流IDではなく、受理した実frameに保持したKatanA epoch。
                require(integer(item.get("katana_frame_renderer_session_epoch"), "actual frame renderer epoch", minimum=1)
                        == observation["frame_session"], "reload frame session differs from actual accepted frame")
            if packet["name"] == "scroll":
                require(item["scroll_y"] == observation["scroll_y"], "scroll coordinates differ from actual receipt")
    elif packet["kind"] == "office":
        for raw_receipt, observation in ((before, packet["before"]), (after, packet["after"])):
            items = raw_receipt.get("document_observations")
            matches = [item for item in items if digest(item["uri"].encode()) == packet["uri_sha256"]
                       and item["generation"] == packet["generation"]] if isinstance(items, list) else []
            require(len(matches) == 1 and all(matches[0].get(key) == observation[key] for key in ("source_revision", "idle", "frame")),
                    "Office operation differs from actual source/frame observation")
    return result
