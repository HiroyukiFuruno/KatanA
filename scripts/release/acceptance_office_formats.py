from __future__ import annotations

from acceptance_fixtures import MODULE, Path, math


class OfficeFormatsCases:
    def test_normal_close_requires_measured_duration_for_every_run_kind(self) -> None:
        selectors = (
            lambda evidence: evidence["html"],
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"],
            lambda evidence: evidence["office_fixtures"][0]["packaged_run"],
        )
        for select in selectors:
            self.assert_rejected(lambda evidence: select(evidence).pop("close_ms"))
            for duration in (5000.1, -1, True, "100", None, math.nan, math.inf):
                with self.subTest(select=select, duration=duration):
                    self.assert_rejected(
                        lambda evidence: select(evidence).update(close_ms=duration)
                    )

    def test_normal_close_accepts_exact_deadline_for_every_run_kind(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            evidence["html"]["close_ms"] = 5000
            for record in evidence["packaged_targets"].values():
                record["close_ms"] = 5000
            for record in evidence["office_fixtures"]:
                record["packaged_run"]["close_ms"] = 5000
            self.write_evidence(root, evidence)
            MODULE.verify(root)

    def test_packaged_target_contract_fields_are_required(self) -> None:
        mutations = (
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(runner_mode="in_process"),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(clean_machine=False),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(normal_close=False),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(heartbeat_frame_after=1),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(cpu_percent=float("nan")),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(rss_bytes=0),
            lambda evidence: evidence["packaged_targets"]["linux-x86_64"].update(main_path="KatanA"),
        )
        for mutation in mutations:
            self.assert_rejected(mutation)

    def test_office_formats_and_input_hashes_are_distinct(self) -> None:
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0].update(format="pdf")
        )
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][1].update(
                input_sha256=evidence["office_fixtures"][0]["input_sha256"]
            )
        )

    def test_office_requires_six_distinct_results_and_xlsx_pptx(self) -> None:
        self.assert_rejected(lambda evidence: evidence["office_fixtures"].pop())
        self.assert_rejected(
            lambda evidence: [record.update(format="docx") for record in evidence["office_fixtures"]]
        )

    def test_office_requires_the_supplied_docx_in_addition_to_original_six(self) -> None:
        def remove_docx(evidence: dict[str, object]) -> None:
            evidence["office_fixtures"][:] = [
                record for record in evidence["office_fixtures"] if record["format"] != "docx"
            ]

        self.assert_rejected(remove_docx)

    def test_supplied_docx_requires_hash_format_and_fidelity_bound_run(self) -> None:
        def docx_record(evidence: dict[str, object]) -> dict[str, object]:
            return next(record for record in evidence["office_fixtures"] if record["format"] == "docx")

        self.assert_rejected(
            lambda evidence: docx_record(evidence).update(input_sha256="c" * 64)
        )
        self.assert_rejected(
            lambda evidence: docx_record(evidence).update(format="xlsx")
        )
        self.assert_rejected(
            lambda evidence: docx_record(evidence).pop("fidelity")
        )
        self.assert_rejected(
            lambda evidence: docx_record(evidence)["packaged_run"].update(
                fixture_sha256="c" * 64
            )
        )

    def test_sha_requires_exact_hex(self) -> None:
        self.assert_rejected(
            lambda evidence: evidence.update(cargo_lock_sha256="+" + "a" * 63)
        )

    def test_schema_version_boolean_fails(self) -> None:
        self.assert_rejected(lambda evidence: evidence.update(schema_version=True))

    def test_schema_version_float_and_string_fail(self) -> None:
        self.assert_rejected(lambda evidence: evidence.update(schema_version=1.0))
        self.assert_rejected(lambda evidence: evidence.update(schema_version="1"))

    def test_supplied_input_format_mapping_is_enforced(self) -> None:
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0].update(format="pptx")
        )
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0].update(input_sha256="c" * 64)
        )
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"].pop()
        )
