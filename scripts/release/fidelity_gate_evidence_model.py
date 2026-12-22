from __future__ import annotations

from fidelity_gate_fixtures import EVIDENCE


def evidence_model(root, digest):
        return {
            "schema_version": 1,
            "target": "v0.22.42",
            "runner_mode": "packaged_main",
            "published_registry_graph": True,
            "cargo_lock_sha256": EVIDENCE.sha256_bytes((root / "Cargo.lock").read_bytes()),
            "source_tree_sha256": EVIDENCE.source_tree_sha256(root),
            "published_dependencies": {
                name: {"version": version, "source": EVIDENCE.CRATES_IO_SOURCE}
                for name, version in (
                    ("katana-document-viewer", "0.5.7"),
                    ("katana-render-runtime", "0.4.21"),
                    ("katana-ui-core", "0.3.17"),
                )
            },
            "html": {
                "fixture_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                "runner_mode": "packaged_main",
                "status": "passed",
                "first_frame_ms": 1000,
                "cpu_percent": 50,
                "rss_bytes": 100000,
                "normal_close": True,
                "close_ms": 100,
                "comparison": {
                    "contract": "scripts/release/document-fidelity-contracts/html-v0.22.42.json",
                    "contract_sha256": "",
                    "reference_sha256": "c" * 64,
                    "measured_sha256": "d" * 64,
                    "input_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                    "producer_mode": "packaged_main",
                    "viewports": {"reference": {"width": 1280, "height": 900}, "measured": {"width": 1280, "height": 900}},
                    "input": {"fixture_sha256": EVIDENCE.ORIGINAL_HTML_SHA256, "anchor": "#s15"},
                    "navigation": {"from_fragment": "", "to_fragment": "#s15", "frame_before": 1, "frame_after": 2},
                    "geometry": {"sticky_toc": {
                        "reference": {"x": 0, "y": 0, "width": 240, "height": 900},
                        "measured": {"x": 0, "y": 0, "width": 240, "height": 900},
                    }, "main": {
                        "reference": {"x": 240, "y": 0, "width": 1040, "height": 900},
                        "measured": {"x": 240, "y": 0, "width": 1040, "height": 900},
                    }, "visible_section": {
                        "reference": {"x": 240, "y": 0, "width": 1040, "height": 900},
                        "measured": {"x": 240, "y": 0, "width": 1040, "height": 900},
                    }},
                    "active_toc": {"reference": "#s15", "measured": "#s15"},
                    "visible_section_state": {"reference": "#s15", "measured": "#s15"},
                },
            },
            "packaged_targets": {
                target: {
                    "status": "passed",
                    "runner_mode": "packaged_main",
                    "clean_machine": True,
                    "normal_close": True,
                    "close_ms": 100,
                    "pid": 100,
                    "sidecar_pid": 101,
                    "heartbeat_frame_before": 1,
                    "heartbeat_frame_after": 2,
                    "cpu_percent": 50,
                    "rss_bytes": 100000,
                    "main_path": "/release/KatanA",
                    "sidecar_path": "/release/kdv-office-worker",
                    "observed_sidecar_path": "/release/kdv-office-worker",
                    "main_sha256": digest,
                    "sidecar_sha256": "b" * 64,
                    "observed_main_sha256": digest,
                    "observed_sidecar_sha256": "b" * 64,
                }
                for target in EVIDENCE.SUPPORTED_TARGETS
            },
            "office_fixtures": [
                {
                    "format": format_name,
                    "status": "passed",
                    "input_sha256": input_sha,
                    "first_frame_ms": 1000,
                    "item_count": 1,
                    "fidelity": {
                        "contract": f"scripts/release/document-fidelity-contracts/office-v0.22.42-{index}.json",
                        "run_id": f"synthetic-office-run-{index}",
                        "reference_sha256": "c" * 64,
                        "measured_sha256": "d" * 64,
                        "input_sha256": input_sha,
                        "contract_sha256": "",
                        "producer_mode": "packaged_main",
                        "viewports": {"reference": {"width": 1280, "height": 900}, "measured": {"width": 1280, "height": 900}},
                        "missing_elements": {"count": 0},
                        "geometry": {"synthetic-element": {"reference": {"x": 0, "y": 0, "width": 10, "height": 10}, "measured": {"x": 0, "y": 0, "width": 10, "height": 10}}},
                    },
                    "release_worker": True,
                    "packaged_target": "linux-x86_64",
                    "packaged_run": {
                        "run_id": f"synthetic-office-run-{index}",
                        "fixture_sha256": input_sha,
                        "status": "passed",
                        "runner_mode": "packaged_main",
                        "clean_machine": True,
                        "normal_close": True,
                        "close_ms": 100,
                        "pid": 200 + index * 2,
                        "sidecar_pid": 201 + index * 2,
                        "heartbeat_frame_before": 10,
                        "heartbeat_frame_after": 11,
                        "cpu_percent": 50.0,
                        "rss_bytes": 200_000_001,
                        "main_path": "/release/KatanA",
                        "sidecar_path": "/release/kdv-office-worker",
                        "observed_sidecar_path": "/release/kdv-office-worker",
                        "main_sha256": digest,
                        "sidecar_sha256": "b" * 64,
                        "observed_main_sha256": digest,
                        "observed_sidecar_sha256": "b" * 64,
                        "cold_rss_bytes": 200_000_000,
                        "after_close_rss_bytes": 200_000_001,
                    },
                }
                for index, (input_sha, format_name) in enumerate(EVIDENCE.SUPPLIED_OFFICE_FIXTURES.items())
            ],
        }
