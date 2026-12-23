from __future__ import annotations

from acceptance_fixtures import MODULE, Path, json


class ArtifactBindingsCases:
    def write_evidence(self, root: Path, evidence: dict[str, object]) -> None:
        path = root / MODULE.EVIDENCE_RELATIVE
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(evidence), encoding="utf-8")

    def bind_html_host_actions(self, root: Path, evidence: dict[str, object]) -> None:
        html = evidence["html"]
        comparison = html["comparison"]
        artifact_path = root / comparison["measured_artifact"]
        artifact = json.loads(artifact_path.read_text(encoding="utf-8"))
        fixture_sha = html["fixture_sha256"]
        artifact["host_actions"] = {
            "scroll": {
                "input_received": True,
                "frame_before": 2,
                "frame_after": 3,
                "source_sha256": fixture_sha,
            },
            "reload": {
                "input_received": True,
                "session_before": 1,
                "session_after": 2,
                "frame_after": 1,
                "frame_session": 2,
                "source_sha256": fixture_sha,
            },
            "dirty_source": {
                "before_sha256": fixture_sha,
                "after_sha256": fixture_sha,
                "modified_before": True,
                "modified_after": True,
            },
        }
        artifact_path.write_text(json.dumps(artifact), encoding="utf-8")
        digest = MODULE.sha256_bytes(artifact_path.read_bytes())
        comparison["measured_sha256"] = digest
        html["packaged_run"]["render_output"]["metrics_sha256"] = digest
        comparison["disposition"] = {"status": "matched"}

    def approved_pptx_first_frame_miss(self, root: Path, evidence: dict[str, object]) -> dict[str, object]:
        self.bind_html_host_actions(root, evidence)
        pptx = next(record for record in evidence["office_fixtures"] if record["format"] == "pptx")
        pptx["first_frame_ms"] = 15000.001
        pptx["first_frame_disposition"] = {
            "status": "known_krr_pptx_first_frame_miss",
            "owner": "KRR",
            "approval": "2026-10-24-pptx-krr-advance-publication",
            "release_target": "v0.22.42",
            "scope": "katana-host",
            "limit_ms": 15000,
            "measured_first_frame_ms": 15000.001,
            "unmet": True,
        }
        return pptx

    def assert_rejected(self, mutate) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            mutate(evidence)
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def assert_host_rejected(self, mutate) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            pptx = self.approved_pptx_first_frame_miss(root, evidence)
            mutate(root, evidence, pptx)
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify_office(root, evidence["office_fixtures"], evidence["packaged_targets"], host_scope=True)
