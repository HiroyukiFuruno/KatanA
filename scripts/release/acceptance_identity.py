from __future__ import annotations

from acceptance_fixtures import MODULE, Path, math, tempfile


class IdentityCases:
    def test_valid_evidence_passes(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            self.write_evidence(root, self.valid_evidence(root))
            MODULE.verify(root)

    def test_missing_evidence_fails_closed(self) -> None:
        with self.repository() as directory:
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(Path(directory))

    def test_in_process_and_nonfinite_values_fail(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["runner_mode"] = "in_process"
            evidence["html"]["cpu_percent"] = math.nan  # type: ignore[index]
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def test_nonfinite_metric_fails(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["html"]["cpu_percent"] = math.nan  # type: ignore[index]
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def test_invalid_hash_type_fails(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["cargo_lock_sha256"] = math.inf
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def test_stale_lock_hash_fails(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["cargo_lock_sha256"] = "b" * 64
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def test_unpublished_graph_fails(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["published_registry_graph"] = False
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)

    def test_invalid_identity_type_fails(self) -> None:
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(pid="100")
        )

    def test_sidecar_identity_fields_are_required(self) -> None:
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].pop("sidecar_pid")
        )
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(sidecar_pid=0)
        )
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(sidecar_pid=True)
        )
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(sidecar_pid=100)
        )
        self.assert_rejected(
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(
                observed_sidecar_path="/release/other-worker"
            )
        )

    def test_source_tree_requires_git(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.source_paths(root)
