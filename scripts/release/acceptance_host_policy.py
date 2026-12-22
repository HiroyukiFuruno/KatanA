from __future__ import annotations

from acceptance_fixtures import MODULE, Path, math


class HostPolicyCases:
    def test_office_first_frame_has_15000_ms_inclusive_limit(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["office_fixtures"][0]["first_frame_ms"] = 15000
            self.write_evidence(root, evidence)
            MODULE.verify(root)

        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0].update(first_frame_ms=15000.001)
        )

    def test_shared_office_validator_allows_only_approved_pptx_first_frame_miss(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            self.approved_pptx_first_frame_miss(root, evidence)
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)
            MODULE.verify_office(root, evidence["office_fixtures"], evidence["packaged_targets"], host_scope=True)

    def test_host_entrypoint_does_not_accept_the_legacy_strict_schema(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root, scope="katana-host")

    def test_host_scope_rejects_pptx_disposition_outside_exact_boundary(self) -> None:
        def unknown(root, evidence, pptx):
            pptx["first_frame_disposition"]["score"] = 95

        def mismatched_measurement(root, evidence, pptx):
            pptx["first_frame_disposition"]["measured_first_frame_ms"] = 15000.002

        cases = (
            lambda root, evidence, pptx: pptx.pop("first_frame_disposition"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].pop("unmet"),
            unknown,
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(status="passed"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(owner="other"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(approval="other"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(release_target="v0.22.43"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(scope="strict"),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(limit_ms=15001),
            lambda root, evidence, pptx: pptx["first_frame_disposition"].update(unmet=False),
            mismatched_measurement,
            lambda root, evidence, pptx: pptx.update(first_frame_ms=15000),
            lambda root, evidence, pptx: pptx.update(first_frame_ms=True),
            lambda root, evidence, pptx: pptx.update(first_frame_ms=math.nan),
            lambda root, evidence, pptx: pptx.update(first_frame_ms=math.inf),
        )
        for mutate in cases:
            with self.subTest(mutate=mutate):
                self.assert_host_rejected(mutate)

    def test_host_scope_rejects_office_and_acceptance_regressions(self) -> None:
        def copy_disposition(format_name):
            def mutate(root, evidence, pptx):
                record = next(item for item in evidence["office_fixtures"] if item["format"] == format_name)
                record["first_frame_ms"] = pptx["first_frame_ms"]
                record["first_frame_disposition"] = dict(pptx["first_frame_disposition"])
            return mutate

        def cycle(root, evidence, pptx):
            self._mutate_resource_cycle(
                evidence,
                root,
                lambda artifact, run: artifact["cycles"][0]["office"].update(close_completed=False),
            )

        cases = (
            copy_disposition("docx"),
            copy_disposition("xlsx"),
            lambda root, evidence, pptx: pptx["packaged_run"].update(normal_close=False),
            lambda root, evidence, pptx: pptx["packaged_run"].update(
                after_close_rss_bytes=pptx["packaged_run"]["cold_rss_bytes"] + 196608 * 1024 + 1
            ),
            cycle,
            lambda root, evidence, pptx: pptx["fidelity"]["missing_elements"].update(count=1),
        )
        for mutate in cases:
            with self.subTest(mutate=mutate):
                self.assert_host_rejected(mutate)

    def test_assets_are_in_source_tree_hash(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            assets = root / "assets"
            assets.mkdir()
            (assets / "fixture.bin").write_bytes(b"before")
            evidence = self.valid_evidence(root)
            (assets / "fixture.bin").write_bytes(b"after")
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)
