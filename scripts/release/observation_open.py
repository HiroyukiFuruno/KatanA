from __future__ import annotations

from datetime import datetime
from datetime import timezone
import hashlib
import json
from pathlib import Path
import time
from observation_status import ReceiptWatch, Status, WatchError, ensure_run_outputs


def identity(recorder, run: Path, expected_pid: int | None = None,
             expected_start: str | None = None) -> tuple[int, dict]:
    pid, actual = recorder.run_identity(run)
    if expected_pid is not None and (pid != expected_pid or actual.get("start_identity") != expected_start):
        raise WatchError("application PID/start identity changed")
    return pid, actual


def snapshot(recorder, run: Path, pid: int):
    from document_host_io import read
    path = run / "resource-receipts" / "latest.json"
    if path.is_symlink() or not path.is_file():
        raise WatchError("latest receipt missing or unsafe")
    first = read(path)
    if read(path) != first:
        return None
    raw, item = recorder.latest(run, pid)
    if raw != first or read(path) != first:
        return None
    return raw, item


def ready_candidate(recorder, producer, start: dict, item: dict) -> bool:
    from document_host_io import integer, require
    from urllib.parse import unquote, urlsplit
    if item["seq"] <= start["start_seq"]:
        return False
    kind = start["kind"]
    wanted, other = (("html_observations", "document_surfaces") if kind == "html"
                     else ("document_surfaces", "html_observations"))
    surfaces, other_surfaces = item.get(wanted), item.get(other)
    require(other_surfaces == [] and isinstance(surfaces, list) and len(surfaces) <= 1,
            "unexpected competing document surface")
    if not surfaces:
        return False
    surface = surfaces[0]
    require(isinstance(surface, dict), "surface observation is not an object")
    uri = surface.get("source_uri" if kind == "html" else "uri")
    require(isinstance(uri, str), "source URI missing")
    parsed = urlsplit(uri)
    require(parsed.scheme == "file" and parsed.netloc in {"", "localhost"}
            and Path(unquote(parsed.path)) == Path(start["input"]), "foreign source URI")
    generation = integer(surface.get("katana_renderer_session_epoch" if kind == "html" else "generation"),
                         "surface generation", minimum=1)
    if kind == "office":
        observed = item.get("document_observations")
        require(isinstance(observed, list), "Office observation list missing")
        if not observed:
            return False
        require(len(observed) == 1 and isinstance(observed[0], dict), "unexpected Office observations")
        observation = observed[0]
        require(observation.get("uri") == uri and observation.get("generation") == generation
                and observation.get("source_revision") == "sha256:" + start["input_sha256"],
                "foreign Office loaded source")
        require(type(observation.get("idle")) is bool, "Office idle state malformed")
        require("frame" in observation, "Office frame state missing")
        if observation.get("frame") is None or observation["idle"] is False:
            return False
    else:
        integer(surface.get("katana_adapter_instance_id"), "HTML adapter", minimum=1)
        frame_epoch = integer(surface.get("katana_frame_renderer_session_epoch"), "HTML frame epoch", minimum=1)
        require(frame_epoch <= generation, "HTML frame epoch exceeds current session")
        require("loaded_source" in surface, "HTML loaded source state missing")
        state = surface.get("loaded_source")
        if state is not None:
            fnv = producer.input_fnv(Path(start["input"]))
            require(isinstance(state, dict) and state.get("preview_input_fnv1a64")
                    == state.get("last_imported_disk_fnv1a64") == fnv, "foreign HTML loaded source")
        if state is None or frame_epoch < generation:
            return False
    if integer(item.get("host", {}).get("frames"), "host frames") == 0:
        return False
    # Existing source/frame validation remains the sole authority for readiness.
    producer.opened_identity(item, kind, Path(start["input"]), start["input_sha256"])
    return True


def open_stage(args, recorder, status: Status, label: str):
    from document_host_io import moment
    run = args.run_directory
    ensure_run_outputs(run, label, "open")
    recorder.observe_start(run, label, args.input, args.kind)
    start = json.loads((run / (label + ".start.json")).read_text(encoding="utf-8"))
    pid, proc = identity(recorder, run, start["pid"], start["start_identity"])
    producer = recorder.module("_private_ready_observation", "produce-document-host-evidence.py")
    budget = 60 if args.kind == "html" else 15
    deadline = moment(start["observedAt"], "start").timestamp() + budget
    remaining = max(0.0, deadline - time.time())
    monotonic_deadline = time.monotonic() + remaining
    watch = ReceiptWatch(run / "resource-receipts")
    try:
        status.write("watching_open", True, pid=pid, start_identity=proc["start_identity"],
                     label=label, started_at=start["observedAt"], budget_seconds=budget,
                     deadline_at=datetime.fromtimestamp(deadline, timezone.utc).isoformat())
        while True:
            if time.monotonic() >= monotonic_deadline:
                raise WatchError(f"actual frame not ready within original {budget}s budget")
            identity(recorder, run, pid, proc["start_identity"])
            current = snapshot(recorder, run, pid)
            if current is not None and ready_candidate(recorder, producer, start, current[1]):
                recorder.observe_ready(run, label)
                ready = json.loads((run / (label + ".ready.json")).read_text(encoding="utf-8"))
                raw = (run / (label + "-open.receipt.json")).read_bytes()
                from document_host_observation import receipt
                saved = receipt(raw, run.name, pid)
                producer.opened_identity(saved, args.kind, args.input, start["input_sha256"])
                if raw != current[0] or saved["seq"] != ready["seq"]:
                    raise WatchError("ready boundary differs from saved receipt")
                ensure_ready_budget(recorder, start, ready, budget)
                status.write("ready_observed", False, pid=pid, ready_seq=ready["seq"],
                             ready_observed_at=ready["observedAt"],
                             receipt_sha256=hashlib.sha256(raw).hexdigest(),
                             boundary_source="existing recorder observe_ready")
                return
            remaining = monotonic_deadline - time.monotonic()
            if remaining <= 0:
                raise WatchError(f"actual frame not ready within original {budget}s budget")
            watch.wait(min(0.1, remaining))
    finally:
        watch.close()


def ensure_ready_budget(recorder, start: dict, ready: dict, budget: int):
    elapsed = recorder.duration_ms(start["observedAt"], ready["observedAt"])
    if elapsed > budget * 1000:
        raise WatchError(f"recorded first frame exceeded original {budget}s budget")
