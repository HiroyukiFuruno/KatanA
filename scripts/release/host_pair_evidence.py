from __future__ import annotations

from pathlib import Path
from document_host_io import decode
from document_host_io import digest
from document_host_io import fields
from document_host_io import legacy
from document_host_io import require
from document_host_transcript import verify as verify_transcript
from host_operation_evidence import (
    PrivateRun, input_digest, input_fnv, opened_identity, operation, receipt,
)


def pair(root: Path, entry: dict, source: dict, bundle: dict, producer_sha: str,
         controller: dict | None = None) -> dict:
    fields(entry, {"directory", "prefix", "office_input", "html_input", "operations"}, "private run mapping")
    run = PrivateRun(Path(entry["directory"]))
    require(isinstance(entry["prefix"], str) and entry["prefix"] and "/" not in entry["prefix"], "explicit run label prefix required")
    office, html = Path(entry["office_input"]), Path(entry["html_input"])
    inputs = {"office": input_digest(office), "html": input_digest(html)}
    require(run.json("source-identity.before.json") == source and run.json("source-identity.after.json") == source,
            "run source/registry identity changed or was not recorded")
    require(run.json("bundle-identity.before.json") == bundle and run.json("bundle-identity.after.json") == bundle,
            "run actual bundle identity changed or was not recorded")
    expected_head = controller["controller_commit"] if controller is not None else source["source_commit"]
    require(run.raw("head.before").strip().decode() == expected_head
            and run.raw("head.before") == run.raw("head.after"), "run HEAD changed")
    if controller is not None:
        require(run.json("controller-identity.before.json") == controller
                and run.json("controller-identity.after.json") == controller, "run verification controller changed")
        require(run.raw("observer.exit").strip() == b"0", "actual observer did not exit normally")
    pid = int(run.raw("app.pid").decode().strip())
    require(run.raw("app.exit").strip() == b"0", "app did not exit normally")
    raw_lines = run.raw("memory-receipt-observations.jsonl").splitlines()
    require(raw_lines, "all external observations required")
    observations = [decode(line) for line in raw_lines]
    launch_raw = run.raw("launch.json")
    samples = []
    start = None
    for value in observations:
        require(isinstance(value, dict) and isinstance(value.get("memory"), dict), "memory observation missing")
        require(controller is None or value.get("controller_commit") == expected_head,
                "memory observation controller differs from run")
        require(value.get("launch_record_sha256") == digest(launch_raw), "actual launch record differs from process/memory observation")
        memory = value["memory"]
        require(memory.get("status") == "ok" and memory.get("pid") == pid and memory.get("sampler") == "external_process_memory_v2",
                "failed/foreign memory observation cannot be replaced by zero")
        identity = memory.get("identity")
        require(isinstance(identity, dict) and identity.get("executable") == bundle["main_path"], "memory executable differs from actual bundle")
        if start is None:
            start = identity.get("start_identity")
        require(identity.get("start_identity") == start, "PID was reused")
        kernel = value.get("kernel_processes")
        require(isinstance(kernel, dict) and kernel.get("main_alive") is True and isinstance(kernel.get("children"), list),
                "actual OS descendant snapshot missing; do not synthesize no children")
        children = []
        for child in kernel["children"]:
            require(child.get("status") == "observed" and child.get("role") == "office_sidecar"
                    and child.get("identity", {}).get("executable") == bundle["worker_path"]
                    and child.get("executable_sha256") == bundle["sidecar_sha256"],
                    "unobserved/foreign OS child cannot be treated as an absent Office worker")
            child_memory = child.get("memory")
            require(isinstance(child_memory, dict) and child_memory.get("status") == "ok"
                    and child_memory.get("identity") == child["identity"] and child_memory.get("pid") == child["pid"],
                    "actual worker memory/identity missing")
            children.append({"pid": child["pid"], "ppid": child["ppid"], "start_identity": child["identity"]["start_identity"],
                             "role": "office_sidecar", "member": "KatanA Desktop.app/Contents/MacOS/kdv-office-worker",
                             "executable_sha256": child["executable_sha256"], "executable_path_sha256": digest(child["identity"]["executable"].encode()),
                             "rss_bytes": child_memory["rss_bytes"], "physical_footprint_bytes": child_memory["physical_footprint_bytes"],
                             "cpu_percent": child["cpu_percent"], "observed_at": child_memory["observed_at"]})
        samples.append({"receipt_seq": value["receipt_seq"], "receipt_sha256": value["receipt_sha256"],
                        "stable": value["receipt_stable_during_sample"], "observed_at": memory["observed_at"],
                        "finished_at": value["sample_finished_at"], "pid": pid, "start_identity": start,
                        "rss_bytes": memory["rss_bytes"], "physical_footprint_bytes": memory["physical_footprint_bytes"],
                        "host": value["host"], "kdv": value["kdv"], "workers": value["document_workers_live"],
                        "main_cpu_percent": kernel["main_cpu_percent"], "kernel_observed_at": kernel["observed_at"], "children": children})
    from document_host_io import moment
    cutoff = run.json("cold-observed-at.json")["observedAt"]
    cold_candidates = [index for index, sample in enumerate(samples) if sample["stable"]
                       and moment(sample["finished_at"], "cold sample") <= moment(cutoff, "cold cutoff")]
    require(bool(cold_candidates), "cold sample missing")
    cases = []
    for cycle in range(1, 11):
        for kind in ("html", "office"):
            label = f"{entry['prefix']}-cycle{cycle:02}-{kind}"
            result = run.json(label+".result.json")
            require(isinstance(result, dict) and result.get("pid") == pid and result.get("runId") == run.directory.name,
                    "operation result PID/run differs")
            expected_input = html if kind == "html" else office
            require(result.get("filename") == expected_input.name, "result input filename differs")
            opened, open_sha = receipt(run, label+"-open.receipt.json", pid)
            closed, close_sha = receipt(run, label+"-closed.receipt.json", pid)
            uri_sha, generation, adapter, rendered = opened_identity(opened, kind, expected_input, inputs[kind])
            require(opened["seq"] == result.get("openSeq") == result.get("readySeq") and closed["seq"] == result.get("closeSeq"),
                    "result sequence differs from actual open/close receipt")
            require(closed.get("document_surfaces") == [] and closed.get("html_observations") == [], "closed document surface retained")
            selected = [index for index, sample in enumerate(samples) if sample["receipt_seq"] == closed["seq"] and sample["stable"]
                        and moment(sample["observed_at"], "sample") >= moment(result["closeObservedAt"], "close")]
            require(bool(selected), "completed-close stable memory sample missing")
            chosen = samples[selected[0]]
            require(chosen["receipt_sha256"] == close_sha and chosen["host"] == closed["host"]
                    and chosen["kdv"] == closed["kdv"] and chosen["workers"] == closed["document_workers_live"],
                    "external sample differs from actual close receipt")
            disposition = None
            fmt = "html" if kind == "html" else legacy().SUPPLIED_OFFICE_FIXTURES.get(inputs["office"])
            if fmt == "pptx" and result["readyObservedMs"] > 15000:
                from document_fidelity_divergence import PPTX_FIRST_FRAME_APPROVAL
                disposition = {"status": "known_krr_pptx_first_frame_miss", "owner": "KRR", "approval": PPTX_FIRST_FRAME_APPROVAL,
                               "release_target": "v0.22.42", "scope": "katana-host", "limit_ms": 15000,
                               "measured_first_frame_ms": result["readyObservedMs"], "unmet": True}
            cases.append({"cycle": cycle, "kind": kind, "format": fmt, "input_sha256": inputs[kind], "uri_sha256": uri_sha,
                          "generation": generation, "adapter_instance_id": adapter, "open_seq": opened["seq"], "close_seq": closed["seq"],
                          "open_started_at": result["openStartedAt"], "ready_at": result["readyObservedAt"],
                          "ready_ms": result["readyObservedMs"], "close_started_at": result["closeStartedAt"],
                          "closed_at": result["closeObservedAt"], "close_ms": result["closeObservedMs"],
                          "open_receipt_sha256": open_sha, "close_receipt_sha256": close_sha,
                          "selected_sample": selected[0], "first_frame_disposition": disposition, "render_observation": rendered})
    settings = run.json("run-settings.json")
    exit_observed = run.json("app-exit-observed.json")
    require(isinstance(exit_observed, dict) and exit_observed.get("pid") == pid and exit_observed.get("exit_code") == 0,
            "normal exit observation missing")
    require(controller is None or exit_observed.get("controller_commit") == expected_head,
            "exit observation controller differs from run")
    operations = [operation(run, filename, pid, start, inputs, cases, input_fnv(html)) for filename in entry["operations"]]
    terminal = run.json("kernel-processes.after-exit.json")
    require(isinstance(terminal, dict) and terminal.get("main_alive") is False and terminal.get("children") == [],
            "actual OS owned processes remain/unobserved after normal exit")
    transcript = {"schema": "katana-host-transcript-v1", "provenance": source, "run_id": run.directory.name,
                  "target": bundle["target"], "pid": pid, "start_identity": start,
                  "main_sha256": bundle["main_sha256"], "sidecar_sha256": bundle["sidecar_sha256"],
                  "input_sha256": inputs["office"], "html_sha256": inputs["html"], "cold_observed_at": cutoff,
                  "cold_sample": cold_candidates[-1], "samples": samples, "cases": cases, "operations": operations,
                  "quit_started_at": run.json("quit-started-at.json")["observedAt"], "exit_observed_at": exit_observed["observed_at"],
                  "exit_code": 0, "raw_artifacts": sorted(run.inventory), "settings": settings, "producer_sha256": producer_sha}
    transcript["post_exit_processes"] = {key: terminal[key] for key in ("observed_at", "main_alive", "children")}
    if controller is not None:
        transcript["controller"] = controller
    transcript["heartbeat_observations"] = [decode(line) for line in run.raw("heartbeat-observations.jsonl").splitlines()]
    launch = run.json("launch.json")
    require(isinstance(launch, dict) and launch.get("target") == bundle["target"], "actual launch target differs from run map")
    requested = "arm64" if bundle["target"] == "macos-arm64" else "x86_64"
    require(launch.get("argv") == ["/usr/bin/arch", "-"+requested, bundle["main_path"]], "actual launch did not select the claimed slice")
    import json
    transcript["launch"] = {"method": "explicit_macos_arch", "target": launch["target"], "requested_slice": requested,
                            "observer_machine": launch["observer_machine"], "argv_sha256": digest(json.dumps(launch["argv"], separators=(",", ":")).encode())}
    transcript["raw_artifacts"] = sorted(run.inventory)
    helper = legacy()
    verify_transcript(transcript, fixtures=helper.SUPPLIED_OFFICE_FIXTURES, html_sha=helper.ORIGINAL_HTML_SHA256,
                      provenance=source, main_sha=bundle["main_sha256"], worker_sha=bundle["sidecar_sha256"], producer_sha=producer_sha,
                      controller=controller)
    require(input_digest(office) == inputs["office"] and input_digest(html) == inputs["html"], "original input changed while producing evidence")
    return transcript
