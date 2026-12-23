from __future__ import annotations

from datetime import datetime
from datetime import timezone
import json
from pathlib import Path
import time
from observation_open import identity, snapshot
from observation_status import ReceiptWatch, Status, WatchError, ensure_run_outputs


def sample_journal_complete(path: Path) -> bool:
    if path.is_symlink():
        raise WatchError("external sample journal became a symlink")
    if not path.exists():
        return False
    if not path.is_file():
        raise WatchError("external sample journal is not a regular file")
    raw = path.read_bytes()
    for line in raw.split(b"\n")[:-1]:
        if not isinstance(json.loads(line), dict):
            raise WatchError("completed external sample is not an object")
    return not raw or raw.endswith(b"\n")


def stable_close_sample(run: Path, seq: int, receipt_sha: str, pid: int, start_id: str,
                        after: str, expected: dict) -> bool:
    from document_host_observation import stable_sample
    from document_host_io import moment, require
    from document_host_transcript import resources
    journal = run / "memory-receipt-observations.jsonl"
    if not sample_journal_complete(journal):
        return False
    try:
        rows = [json.loads(line) for line in journal.read_bytes().splitlines()]
        if not all(isinstance(row, dict) for row in rows):
            raise WatchError("completed external sample is not an object")
        for row in rows:
            memory = row.get("memory", {})
            if (row.get("receipt_seq") != seq or row.get("receipt_sha256") != receipt_sha
                    or row.get("receipt_stable_during_sample") is not True
                    or memory.get("status") != "ok" or memory.get("pid") != pid
                    or memory.get("identity", {}).get("start_identity") != start_id
                    or moment(memory.get("observed_at"), "sample") < moment(after, "boundary")):
                continue
            values = {"host": row["host"], "kdv": row["kdv"], "workers": row["document_workers_live"],
                      "children": row["kernel_processes"]["children"]}
            require(all(row[key] == expected[key] for key in ("host", "kdv", "document_workers_live")),
                    "observer differs from actual receipt")
            resources(values, idle=False)
            if any(values["host"].values()) or any(values["kdv"].values()) or values["workers"] or values["children"]:
                continue
            return stable_sample(journal, seq, receipt_sha, pid, start_id, memory["observed_at"], expected)
        return False
    except json.JSONDecodeError:
        if not sample_journal_complete(journal):
            return False
        raise
    except (RuntimeError, OSError, KeyError, TypeError):
        # WHY: tolerate only a last line that is still being appended; complete malformed rows remain errors.
        sample_journal_complete(journal)
        raise


def close_stage(args, recorder, status: Status, label: str):
    from document_host_io import digest, moment
    from document_host_observation import receipt
    run = args.run_directory
    ensure_run_outputs(run, label, "close")
    start = json.loads((run / (label + ".start.json")).read_text(encoding="utf-8"))
    ready = json.loads((run / (label + ".ready.json")).read_text(encoding="utf-8"))
    pid, proc = identity(recorder, run, start["pid"], start["start_identity"])
    opened = receipt((run / (label + "-open.receipt.json")).read_bytes(), run.name, pid)
    recorder.observe_close_start(run, label)
    close = json.loads((run / (label + ".close-start.json")).read_text(encoding="utf-8"))
    if close["seq"] < ready["seq"]:
        raise WatchError("close-start sequence moved backwards")
    started = moment(close["observedAt"], "close-start")
    deadline = started.timestamp() + 5
    monotonic_deadline = time.monotonic() + max(0.0, deadline - time.time())
    launch_sha = digest((run / "launch.json").read_bytes())
    watch = ReceiptWatch(run / "resource-receipts")
    closed = None
    try:
        status.write("watching_closed", True, pid=pid, start_identity=proc["start_identity"],
                     label=label, close_started_at=close["observedAt"], budget_seconds=5,
                     deadline_at=datetime.fromtimestamp(deadline, timezone.utc).isoformat(),
                     next_action="parent may close the active document")
        while closed is None:
            identity(recorder, run, pid, proc["start_identity"])
            current = snapshot(recorder, run, pid)
            if current is not None:
                raw, item = current
                if item["seq"] > close["seq"]:
                    from document_host_boundaries import require_closed, require_same_surface
                    if item.get("document_surfaces") or item.get("html_observations"):
                        require_same_surface(opened, item, args.kind)
                    else:
                        require_closed(item)
                    if item.get("document_surfaces") or item.get("html_observations"):
                        remaining = monotonic_deadline - time.monotonic()
                        if remaining <= 0:
                            raise WatchError("document surface remained open beyond original 5s budget")
                        watch.wait(min(0.1, remaining))
                        continue
                    sha = digest(raw)
                    if stable_close_sample(run, item["seq"], sha, pid, proc["start_identity"],
                                           close["observedAt"], item):
                        if snapshot(recorder, run, pid) != current:
                            raise WatchError("receipt changed after idle sample; rejecting race")
                        if time.monotonic() >= monotonic_deadline:
                            raise WatchError("idle close evidence exceeded original 5s budget")
                        recorder.observe_closed(run, label)
                        saved_raw = (run / (label + "-closed.receipt.json")).read_bytes()
                        closed = json.loads((run / (label + ".closed.json")).read_text(encoding="utf-8"))
                        if saved_raw != raw or closed["seq"] != item["seq"]:
                            raise WatchError("recorder saved a different receipt; rejecting race")
                        elapsed = recorder.duration_ms(close["observedAt"], closed["observedAt"])
                        if elapsed > 5000:
                            raise WatchError("recorded close observation exceeded original 5s budget")
                        status.write("waiting_post_closed_sample", False, pid=pid, label=label,
                                     close_seq=closed["seq"], close_receipt_sha256=digest(saved_raw),
                                     close_observed_at=closed["observedAt"], close_observed_ms=elapsed,
                                     sample_timeout_seconds=args.sample_timeout_seconds,
                                     sample_deadline_at=datetime.fromtimestamp(
                                         moment(closed["observedAt"], "closed").timestamp()
                                         + args.sample_timeout_seconds, timezone.utc).isoformat())
                        closed = (saved_raw, item, closed)
                        break
            remaining = monotonic_deadline - time.monotonic()
            if remaining <= 0:
                raise WatchError("closed surface and idle resource boundary not observed within original 5s budget")
            watch.wait(min(0.1, remaining))
    finally:
        watch.close()
    saved_raw, item, closed_meta = closed
    close_sha = digest(saved_raw)
    sample_deadline_at = moment(closed_meta["observedAt"], "closed boundary").timestamp() + args.sample_timeout_seconds
    sample_deadline = time.monotonic() + max(0.0, sample_deadline_at - time.time())
    journal = run / "memory-receipt-observations.jsonl"
    partial = None
    while True:
        if time.monotonic() >= sample_deadline:
            raise WatchError("separate post-close sample deadline expired; original close time unchanged")
        identity(recorder, run, pid, proc["start_identity"])
        complete = sample_journal_complete(journal)
        if complete != partial:
            partial = complete
            status.write("waiting_post_closed_sample" if complete else "waiting_partial_post_closed_sample",
                         False, pid=pid, label=label, close_seq=closed_meta["seq"],
                         close_receipt_sha256=close_sha, close_observed_at=closed_meta["observedAt"],
                         sample_timeout_seconds=args.sample_timeout_seconds)
        if complete and stable_close_sample(run, closed_meta["seq"], close_sha, pid,
                                             proc["start_identity"], closed_meta["observedAt"], item):
            recorder.finish_case(run, label)
            result = json.loads((run / (label + ".result.json")).read_text(encoding="utf-8"))
            status.write("finished", False, pid=pid, label=label, result_path=str(run / (label + ".result.json")),
                         close_seq=result["closeSeq"], close_receipt_sha256=close_sha,
                         close_observed_at=result["closeObservedAt"],
                         result_source="existing recorder finish_case")
            return
        remaining = sample_deadline - time.monotonic()
        if remaining <= 0:
            raise WatchError("separate post-close sample deadline expired; original close time unchanged")
        time.sleep(min(0.1, remaining))
