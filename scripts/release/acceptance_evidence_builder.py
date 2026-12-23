from __future__ import annotations

from acceptance_fixtures import MODULE, Path, bind_render_artifacts


class EvidenceBuilderCases:
    def valid_evidence(self, root: Path) -> dict[str, object]:
        evidence = {
            "schema_version": 1,
            "target": "v0.22.42",
            "runner_mode": "packaged_main",
            "published_registry_graph": True,
            "cargo_lock_sha256": MODULE.sha256_bytes((root / "Cargo.lock").read_bytes()),
            "source_tree_sha256": MODULE.source_tree_sha256(root),
            "published_dependencies": {
                "katana-document-viewer": {"version": "0.5.7", "source": MODULE.CRATES_IO_SOURCE},
                "katana-render-runtime": {"version": "0.4.21", "source": MODULE.CRATES_IO_SOURCE},
                "katana-ui-core": {"version": "0.3.17", "source": MODULE.CRATES_IO_SOURCE},
            },
            "html": {
                "fixture_sha256": MODULE.ORIGINAL_HTML_SHA256,
                "runner_mode": "packaged_main",
                "status": "passed",
                "first_frame_ms": 1000,
                "cpu_percent": 50.0,
                "rss_bytes": 100000,
                "normal_close": True,
                "close_ms": 100,
                "comparison": {
                    "contract": "scripts/release/document-fidelity-contracts/html-v0.22.42.json",
                    "reference_sha256": "c" * 64,
                    "measured_sha256": "d" * 64,
                    "producer_mode": "packaged_main",
                    "viewports": {"reference": {"width": 1280, "height": 900}, "measured": {"width": 1280, "height": 900}},
                    "input": {"fixture_sha256": MODULE.ORIGINAL_HTML_SHA256, "anchor": "#s15"},
                    "navigation": {"from_fragment": "", "to_fragment": "#s15", "frame_before": 1, "frame_after": 2},
                    "geometry": {
                      "sticky_toc": {
                        "reference": {"x": 0, "y": 0, "width": 240, "height": 900},
                        "measured": {"x": 0, "y": 0, "width": 240, "height": 900},
                      },
                      "main": {
                        "reference": {"x": 240, "y": 0, "width": 1040, "height": 900},
                        "measured": {"x": 240, "y": 0, "width": 1040, "height": 900},
                      },
                      "visible_section": {
                        "reference": {"x": 240, "y": 0, "width": 1040, "height": 900},
                        "measured": {"x": 240, "y": 0, "width": 1040, "height": 900},
                      },
                    },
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
                    "cpu_percent": 50.0,
                    "rss_bytes": 100000,
                    "main_path": "/release/KatanA",
                    "sidecar_path": "/release/kdv-office-worker",
                    "observed_sidecar_path": "/release/kdv-office-worker",
                    "main_sha256": "a" * 64,
                    "sidecar_sha256": "b" * 64,
                    "observed_main_sha256": "a" * 64,
                    "observed_sidecar_sha256": "b" * 64,
                }
                for target in MODULE.SUPPORTED_TARGETS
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
                        "main_sha256": "a" * 64,
                        "sidecar_sha256": "b" * 64,
                        "observed_main_sha256": "a" * 64,
                        "observed_sidecar_sha256": "b" * 64,
                        "cold_rss_bytes": 200_000_000,
                        "after_close_rss_bytes": 200_000_001,
                    },
                }
                for index, (input_sha, format_name) in enumerate(MODULE.SUPPLIED_OFFICE_FIXTURES.items())
            ],
        }
        evidence["html"]["comparison"]["contract_sha256"] = MODULE.sha256_bytes((root / "scripts/release/document-fidelity-contracts/html-v0.22.42.json").read_bytes())
        evidence["html"]["comparison"]["reference_artifact"] = "evidence-artifacts/html-reference.json"
        evidence["html"]["comparison"]["measured_artifact"] = "evidence-artifacts/html-measured.json"
        evidence["html"]["comparison"]["reference_sha256"] = MODULE.sha256_bytes((root / "evidence-artifacts/html-reference.json").read_bytes())
        evidence["html"]["comparison"]["measured_sha256"] = MODULE.sha256_bytes((root / "evidence-artifacts/html-measured.json").read_bytes())
        for index, record in enumerate(evidence["office_fixtures"]):
            record["fidelity"]["contract_sha256"] = MODULE.sha256_bytes((root / f"scripts/release/document-fidelity-contracts/office-v0.22.42-{index}.json").read_bytes())
            record["fidelity"]["reference_artifact"] = f"evidence-artifacts/office-{index}-reference.json"
            record["fidelity"]["measured_artifact"] = f"evidence-artifacts/office-{index}-measured.json"
            record["fidelity"]["reference_sha256"] = MODULE.sha256_bytes((root / record["fidelity"]["reference_artifact"]).read_bytes())
            record["fidelity"]["measured_sha256"] = MODULE.sha256_bytes((root / record["fidelity"]["measured_artifact"]).read_bytes())
        bind_render_artifacts(root, evidence, MODULE)
        return evidence
