from __future__ import annotations

from acceptance_fixtures import MODULE, Path, json, subprocess


class ComparisonContractsCases:
    def test_html_measurements_must_be_positive(self) -> None:
        for field in ("first_frame_ms", "rss_bytes"):
            self.assert_rejected(lambda evidence, field=field: evidence["html"].update({field: 0}))

    def test_html_static_pass_does_not_replace_differential_comparison(self) -> None:
        self.assert_rejected(lambda evidence: evidence["html"].pop("comparison"))
        self.assert_rejected(
            lambda evidence: evidence["html"]["comparison"].update(
                input={"fixture_sha256": MODULE.ORIGINAL_HTML_SHA256, "anchor": "#other"}
            )
        )
        self.assert_rejected(
            lambda evidence: evidence["html"]["comparison"]["geometry"]["sticky_toc"]["measured"].update(x=2)
        )
        self.assert_rejected(
            lambda evidence: evidence["html"]["comparison"].update(
                active_toc={"reference": "#s15", "measured": "#s14"}
            )
        )

    def test_office_item_count_does_not_replace_fidelity_comparison(self) -> None:
        self.assert_rejected(lambda evidence: evidence["office_fixtures"][0].pop("fidelity"))
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(
                missing_elements={"count": 1}
            )
        )
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(
                geometry={"synthetic-element": {"reference": {"x": 0, "y": 0, "width": 10, "height": 10}, "measured": {"x": 2, "y": 0, "width": 10, "height": 10}}}
            )
        )
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(
                contract_sha256="a" * 64
            )
        )

    def test_comparison_contract_edges_fail_closed_and_signed_coordinates_are_valid(self) -> None:
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"].update(contract="/tmp/contract.json"))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"].update(contract="scripts/release/document-fidelity-contracts/../x.json"))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"].pop("producer_mode"))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"]["navigation"].update(to_fragment="#other"))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"]["navigation"].update(frame_after=1))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"]["navigation"].update(frame_before=True))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"]["viewports"].update(measured={"width": 1, "height": 1}))
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"].update(active_toc={"reference": None, "measured": None}))
        self.assert_rejected(lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(geometry={}))
        self.assert_rejected(lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(missing_elements={"count": -1}))
        self.assert_rejected(lambda evidence: evidence["office_fixtures"][0]["fidelity"].update(geometry={"synthetic-element": {"reference": {"x": 0, "y": 0, "width": 10, "height": 10}, "measured": {"x": 0, "y": 0, "width": 10, "height": 10}, "delta": 999}}))

        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["html"]["comparison"]["geometry"]["sticky_toc"]["measured"]["x"] = -0.5
            measured_path = root / "evidence-artifacts/html-measured.json"
            measured = json.loads(measured_path.read_text(encoding="utf-8"))
            measured["geometry"]["sticky_toc"]["x"] = -0.5
            measured_path.write_text(json.dumps(measured), encoding="utf-8")
            evidence["html"]["comparison"]["measured_sha256"] = MODULE.sha256_bytes(measured_path.read_bytes())
            evidence["html"]["packaged_run"]["render_output"]["metrics_sha256"] = evidence["html"]["comparison"]["measured_sha256"]
            self.write_evidence(root, evidence)
            MODULE.verify(root)

    def test_contract_files_are_versioned_bound_and_not_excluded_from_source_hash(self) -> None:
        for mutation in ("changed", "untracked", "symlink"):
            with self.subTest(mutation=mutation), self.repository() as directory:
                root = Path(directory)
                evidence = self.valid_evidence(root)
                contract = root / evidence["html"]["comparison"]["contract"]
                if mutation == "changed":
                    previous_hash = MODULE.source_tree_sha256(root)
                    contract.write_text(contract.read_text() + "\n", encoding="utf-8")
                    self.assertNotEqual(previous_hash, MODULE.source_tree_sha256(root))
                elif mutation == "untracked":
                    subprocess.run(["git", "-C", str(root), "rm", "--cached", "--", str(contract)], check=True, capture_output=True, env=MODULE.git_environment())
                else:
                    target = contract.with_name("replacement.json")
                    contract.rename(target)
                    contract.symlink_to(target.name)
                self.write_evidence(root, evidence)
                with self.assertRaises(MODULE.AcceptanceEvidenceError):
                    MODULE.verify(root)
                with self.assertRaises(MODULE.AcceptanceEvidenceError):
                    MODULE.verify_html_comparison(root, evidence["html"])

    def test_missing_contract_hash_is_not_repaired_and_identical_render_hashes_are_valid(self) -> None:
        self.assert_rejected(lambda evidence: evidence["html"]["comparison"].pop("contract_sha256"))
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            comparison = evidence["html"]["comparison"]
            self.assertEqual(evidence["html"]["packaged_run"]["render_output"]["sha256"], json.loads((root / comparison["reference_artifact"]).read_text())["render"]["sha256"])
            self.write_evidence(root, evidence)
            MODULE.verify(root)

    def test_real_render_bytes_are_required_and_hash_bound(self) -> None:
        for side in ("reference", "measured"):
            for mutation in ("missing", "tampered", "json_instead_of_png", "symlink"):
                with self.subTest(side=side, mutation=mutation), self.repository() as directory:
                    root = Path(directory)
                    evidence = self.valid_evidence(root)
                    path = root / f"evidence-artifacts/html-{side}.png"
                    if mutation == "missing":
                        path.unlink()
                    elif mutation == "tampered":
                        path.write_bytes(path.read_bytes() + b"tampered")
                    elif mutation == "json_instead_of_png":
                        path.write_text("{}")
                    else:
                        target = path.with_suffix(".other.png")
                        path.rename(target)
                        path.symlink_to(target.name)
                    self.write_evidence(root, evidence)
                    with self.assertRaises(MODULE.AcceptanceEvidenceError):
                        MODULE.verify(root)
