from __future__ import annotations

from fidelity_gate_evidence_model import evidence_model
from fidelity_gate_fixtures import EVIDENCE, Path, bind_render_artifacts, json, subprocess


class EvidenceWriterCases:
    def write_valid_evidence(
        self,
        root: Path,
        *,
        evidence_parent: Path | None = None,
        with_host_actions: bool = False,
    ) -> None:
        (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
        (root / "crates").mkdir()
        (root / "crates" / "source.rs").write_text("pub fn source() {}\n", encoding="utf-8")
        lock = """[[package]]
name = "katana-document-viewer"
version = "0.5.7"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "katana-render-runtime"
version = "0.4.21"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "katana-ui-core"
version = "0.3.17"
source = "registry+https://github.com/rust-lang/crates.io-index"
"""
        (root / "Cargo.lock").write_text(lock, encoding="utf-8")
        subprocess.run(
            ["git", "-C", str(root), "init", "-q"],
            check=True,
            env=EVIDENCE.git_environment(),
        )
        digest = "a" * 64
        evidence = evidence_model(root, digest)
        evidence_path = (
            evidence_parent or root / EVIDENCE.EVIDENCE_RELATIVE
        ) / "evidence" / "document-acceptance-v0.22.42.json"
        contracts = root / "scripts/release/document-fidelity-contracts"
        contracts.mkdir(parents=True)
        artifacts = root / "evidence-artifacts"
        artifacts.mkdir()
        html_geometry = {"sticky_toc": {"x": 0, "y": 0, "width": 240, "height": 900}, "main": {"x": 240, "y": 0, "width": 1040, "height": 900}, "visible_section": {"x": 240, "y": 0, "width": 1040, "height": 900}}
        for filename in ("html-reference.json", "html-measured.json"):
            (artifacts / filename).write_text(json.dumps({"input_sha256": EVIDENCE.ORIGINAL_HTML_SHA256, "geometry": html_geometry}), encoding="utf-8")
        html_contract = {"input_sha256": EVIDENCE.ORIGINAL_HTML_SHA256, "reference_sha256": EVIDENCE.sha256_bytes((artifacts / "html-reference.json").read_bytes()), "reference_renderer": "chromeHTML", "viewport": {"width": 1280, "height": 900}, "reference_artifact": "evidence-artifacts/html-reference.json", "geometry": {target: {"reference": rect, "tolerance": 1} for target, rect in {"sticky_toc": {"x": 0, "y": 0, "width": 240, "height": 900}, "main": {"x": 240, "y": 0, "width": 1040, "height": 900}, "visible_section": {"x": 240, "y": 0, "width": 1040, "height": 900}}.items()}}
        (contracts / "html-v0.22.42.json").write_text(json.dumps(html_contract), encoding="utf-8")
        evidence["html"]["comparison"]["contract_sha256"] = EVIDENCE.sha256_bytes((contracts / "html-v0.22.42.json").read_bytes())
        evidence["html"]["comparison"]["reference_artifact"] = "evidence-artifacts/html-reference.json"
        evidence["html"]["comparison"]["measured_artifact"] = "evidence-artifacts/html-measured.json"
        evidence["html"]["comparison"]["reference_sha256"] = EVIDENCE.sha256_bytes((artifacts / "html-reference.json").read_bytes())
        evidence["html"]["comparison"]["measured_sha256"] = EVIDENCE.sha256_bytes((artifacts / "html-measured.json").read_bytes())
        for index, record in enumerate(evidence["office_fixtures"]):
            for suffix in ("reference", "measured"):
                (artifacts / f"office-{index}-{suffix}.json").write_text(json.dumps({"input_sha256": record["input_sha256"], "geometry": {"synthetic-element": {"x": 0, "y": 0, "width": 10, "height": 10}}}), encoding="utf-8")
            contract = {"input_sha256": record["input_sha256"], "reference_sha256": EVIDENCE.sha256_bytes((artifacts / f"office-{index}-reference.json").read_bytes()), "reference_renderer": "sourceOffice", "viewport": {"width": 1280, "height": 900}, "reference_artifact": f"evidence-artifacts/office-{index}-reference.json", "missing_elements_tolerance": 0, "geometry": {"synthetic-element": {"reference": {"x": 0, "y": 0, "width": 10, "height": 10}, "tolerance": 1}}}
            contract_path = contracts / f"office-v0.22.42-{index}.json"
            contract_path.write_text(json.dumps(contract), encoding="utf-8")
            record["fidelity"]["contract_sha256"] = EVIDENCE.sha256_bytes(contract_path.read_bytes())
            record["fidelity"]["reference_artifact"] = f"evidence-artifacts/office-{index}-reference.json"
            record["fidelity"]["measured_artifact"] = f"evidence-artifacts/office-{index}-measured.json"
            record["fidelity"]["reference_sha256"] = EVIDENCE.sha256_bytes((artifacts / f"office-{index}-reference.json").read_bytes())
            record["fidelity"]["measured_sha256"] = EVIDENCE.sha256_bytes((artifacts / f"office-{index}-measured.json").read_bytes())
        bind_render_artifacts(root, evidence, EVIDENCE)
        if with_host_actions:
            comparison = evidence["html"]["comparison"]
            measured_path = root / comparison["measured_artifact"]
            measured = json.loads(measured_path.read_text(encoding="utf-8"))
            measured["host_actions"] = {
                "scroll": {
                    "input_received": True,
                    "frame_before": 2,
                    "frame_after": 3,
                    "source_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                },
                "reload": {
                    "input_received": True,
                    "session_before": 1,
                    "session_after": 2,
                    "frame_after": 1,
                    "frame_session": 2,
                    "source_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                },
                "dirty_source": {
                    "before_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                    "after_sha256": EVIDENCE.ORIGINAL_HTML_SHA256,
                    "modified_before": True,
                    "modified_after": True,
                },
            }
            measured_path.write_text(json.dumps(measured), encoding="utf-8")
            measured_sha256 = EVIDENCE.sha256_bytes(measured_path.read_bytes())
            comparison["measured_sha256"] = measured_sha256
            evidence["html"]["packaged_run"]["render_output"][
                "metrics_sha256"
            ] = measured_sha256
            comparison["disposition"] = {"status": "matched"}
        subprocess.run(["git", "-C", str(root), "add", "-f", str(contracts)], check=True, env=EVIDENCE.git_environment())
        evidence["source_tree_sha256"] = EVIDENCE.source_tree_sha256(root)
        evidence_path.parent.mkdir(parents=True)
        evidence_path.write_text(json.dumps(evidence), encoding="utf-8")
