from __future__ import annotations

import copy
from datetime import datetime, timedelta, timezone
import hashlib
import json
import os
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

import document_host_heartbeat as heartbeat
from document_host_io import HostEvidenceError, decode, digest, reference
from document_host_transcript import HOST, KDV, verify
from document_host_acceptance import assessments, same_source_content
from document_host_publication import module


def test_sha(label: str) -> str:
    return hashlib.sha256(("SYNTHETIC-UNIT-TEST-ONLY:"+label).encode()).hexdigest()


def source_state() -> dict:
    return {"preview_input_fnv1a64": "0123456789abcdef", "last_imported_disk_fnv1a64": "0123456789abcdef",
            "document_revision": 1, "saved_revision": 1, "dirty": False, "is_reference": False}


def fixture(fmt: str = "docx") -> dict:
    base = datetime(2026, 10, 25, tzinfo=timezone.utc)
    stamp = lambda ms: (base+timedelta(milliseconds=ms)).isoformat()
    pid, start, main, worker, input_sha, html_sha = 123, "456", test_sha("main"), test_sha("worker"), test_sha(fmt), test_sha("html")
    source = {"source_commit": "a"*40, "source_tree_sha256": test_sha("source"),
              "cargo_lock_sha256": test_sha("lock"), "published_dependencies": {}}
    samples = []

    def sample(seq, at, receipt_sha):
        return {"receipt_seq": seq, "receipt_sha256": receipt_sha, "stable": True, "observed_at": stamp(at),
                "finished_at": stamp(at+1), "pid": pid, "start_identity": start, "rss_bytes": 1000000,
                "physical_footprint_bytes": 2000000, "host": dict.fromkeys(HOST, 0), "kdv": dict.fromkeys(KDV, 0), "workers": 0,
                "main_cpu_percent": 1.0, "kernel_observed_at": stamp(at), "children": []}

    samples.append(sample(1, 0, test_sha("cold-receipt")))
    cases = []
    raw_digests = set()
    for index in range(20):
        kind = "html" if index % 2 == 0 else "office"
        at = 100 + index*200
        open_sha, close_sha = test_sha(f"open{index}"), test_sha(f"close{index}")
        raw_digests.update((open_sha, close_sha))
        if kind == "office":
            active = sample(index*10+2, at+60, open_sha)
            active["children"] = [{"pid": 500+index, "ppid": pid, "start_identity": str(1000+index), "role": "office_sidecar",
                                   "member": "KatanA Desktop.app/Contents/MacOS/kdv-office-worker", "executable_sha256": worker,
                                   "executable_path_sha256": test_sha("private-path"), "rss_bytes": 100000, "physical_footprint_bytes": 90000,
                                   "cpu_percent": 1.0, "observed_at": stamp(at+60)}]
            active["host"]["frames"] = 1
            active["workers"] = 1
            samples.append(active)
        samples.append(sample(index*10+9, at+120, close_sha))
        rendered = {"kind": "html", "loaded_source": source_state(), "input_fnv1a64": "0123456789abcdef",
                    "frame_generation": 1, "viewport_width": 1280, "viewport_height": 900, "content_height": 2000, "scroll_y": 0} if kind == "html" else {
                    "kind": "office", "source_revision": "sha256:"+input_sha, "idle": True,
                    "frame": {"format": fmt, "active_index": 0, "item_count": 2, "surface_kind": "Grid" if fmt == "xlsx" else "Page"}}
        cases.append({"cycle": index//2+1, "kind": kind, "format": "html" if kind == "html" else fmt,
                      "input_sha256": html_sha if kind == "html" else input_sha,
                      "uri_sha256": test_sha(kind+"URI"), "generation": 1 if kind == "html" else index//2+1,
                      "adapter_instance_id": index//2+1 if kind == "html" else None,
                      "open_seq": index*10+2, "close_seq": index*10+9,
                      "open_started_at": stamp(at), "ready_at": stamp(at+50), "ready_ms": 50,
                      "close_started_at": stamp(at+100), "closed_at": stamp(at+110), "close_ms": 10,
                      "open_receipt_sha256": open_sha, "close_receipt_sha256": close_sha,
                      "selected_sample": len(samples)-1, "first_frame_disposition": None, "render_observation": rendered})
    heartbeats = []
    for index in range(44):
        observation = {"status": "observed", "observed_at": stamp(index*100), "monotonic_ns": 1_000_000_000+index*100_000_000,
                       "frame": index+1, "mtime_ns": 1_000_000_000+index*100_000_000,
                       "sha256": hashlib.sha256(f"first-frame\nframe={index+1}\n".encode()).hexdigest()}
        heartbeats.append(dict(observation, attempts=[dict(observation)]))
    return {"schema": "katana-host-transcript-v1", "provenance": source, "run_id": "synthetic-unit-fixture-only",
            "target": "macos-arm64", "pid": pid, "start_identity": start, "main_sha256": main, "sidecar_sha256": worker,
            "input_sha256": input_sha, "html_sha256": html_sha, "cold_observed_at": stamp(10), "cold_sample": 0,
            "samples": samples, "cases": cases, "operations": [], "quit_started_at": stamp(4200),
            "exit_observed_at": stamp(4300), "exit_code": 0, "raw_artifacts": sorted(raw_digests),
            "settings": {"debug": True, "readonly_recorder": True, "malloc_inspector": False, "vmmap_inspector": False,
                         "heap_inspector": False, "isolation": "isolated_profile", "clean_machine": False,
                         "protections_disabled": False, "personal_profile_changed": False, "terms_scope": "this_isolated_run_only"},
            "producer_sha256": test_sha("producer"),
            "post_exit_processes": {"observed_at": stamp(4300), "main_alive": False, "children": []},
            "heartbeat_observations": heartbeats,
            "launch": {"method": "explicit_macos_arch", "target": "macos-arm64", "requested_slice": "arm64",
                       "observer_machine": "arm64", "argv_sha256": test_sha("launch")}}


def warm_sample(item: dict) -> dict:
    return item["samples"][item["cases"][1]["selected_sample"]]


def validate(value: dict, fmt: str = "docx"):
    return verify(value, fixtures={test_sha(fmt): fmt}, html_sha=test_sha("html"), provenance=fixture()["provenance"],
                  main_sha=test_sha("main"), worker_sha=test_sha("worker"), producer_sha=test_sha("producer"))


class HeartbeatReadUnitFile:
    def __init__(self, handle, synchronise):
        self.handle, self.synchronise = handle, synchronise

    def __enter__(self):
        self.handle.__enter__()
        return self

    def __exit__(self, *args):
        return self.handle.__exit__(*args)

    def fileno(self):
        return self.handle.fileno()

    def read(self, *args):
        raw = self.handle.read(*args)
        self.synchronise("read")
        return raw


def heartbeat_unit_windows_descriptor(path, _flags):
    """実rename競合のUTだけで、Windowsの読取handleにもdelete共有を許可する。"""
    import ctypes
    from ctypes import wintypes
    import msvcrt
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    create_file = kernel32.CreateFileW
    create_file.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p,
                           wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    create_file.restype = wintypes.HANDLE
    close_handle = kernel32.CloseHandle
    close_handle.argtypes, close_handle.restype = [wintypes.HANDLE], wintypes.BOOL
    generic_read, share_read_write_delete, open_existing, file_attribute_normal = 0x80000000, 0x7, 3, 0x80
    handle = create_file(str(path), generic_read, share_read_write_delete, None,
                         open_existing, file_attribute_normal, None)
    if handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        return msvcrt.open_osfhandle(handle, os.O_RDONLY | os.O_BINARY | os.O_NOINHERIT)
    except BaseException:
        close_handle(handle)
        raise


def operation_fixture(name, kind="html"):
    item = fixture()
    case = item["cases"][0 if kind == "html" else 1]
    raw_sha = test_sha("actual-operation-packet-unit-only")
    before = after = None
    if name == "scroll":
        before = {"scroll_y": 0, "frame_generation": 1, "session": 1,
                  "saved_input_sha256": case["input_sha256"], "loaded_source": source_state()}
        after = dict(before, scroll_y=100, frame_generation=2)
    elif name == "reload":
        before = {"session": 1, "frame_session": 1, "frame_generation": 1,
                  "saved_input_sha256": case["input_sha256"], "loaded_source": source_state()}
        after = dict(before, session=2, frame_session=2)
    elif name == "dirty_source":
        state = dict(source_state(), document_revision=2, dirty=True, preview_input_fnv1a64="fedcba9876543210")
        before = {"loaded_source": state, "saved_input_sha256": case["input_sha256"]}
        after = copy.deepcopy(before)
    else:
        before = {"source_revision": "sha256:"+case["input_sha256"], "idle": True,
                  "frame": {"format": "docx", "active_index": 0, "item_count": 1 if name == "single_item" else 2, "surface_kind": "Page"},
                  "reason": "single_item" if name == "single_item" else None}
        after = copy.deepcopy(before)
        if name != "single_item":
            after["frame"]["active_index"] = 1
    operation = {"name": name, "kind": kind, "input_sha256": case["input_sha256"], "pid": item["pid"], "run_id": item["run_id"],
                 "start_identity": item["start_identity"], "uri_sha256": case["uri_sha256"], "generation": case["generation"],
                 "adapter_instance_id": case["adapter_instance_id"], "seq_before": case["open_seq"],
                 "seq_after": case["open_seq"]+(0 if name == "single_item" else 1),
                 "started_at": case["ready_at"], "completed_at": case["close_started_at"], "before": before, "after": after, "raw_sha256": raw_sha}
    item["operations"] = [operation]
    item["raw_artifacts"].append(raw_sha)
    validate(item)
    return item
