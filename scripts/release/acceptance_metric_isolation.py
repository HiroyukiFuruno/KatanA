from __future__ import annotations

from acceptance_fixtures import MODULE, Path


class MetricIsolationCases:
    def test_resource_cycle_rejects_missing_and_noninteger_physical_footprint(self) -> None:
        cases = (
            lambda artifact: artifact["cold_snapshot"].pop("physical_footprint_bytes"),
            lambda artifact: artifact["cold_snapshot"].update(physical_footprint_bytes=True),
            lambda artifact: artifact["cold_snapshot"].update(physical_footprint_bytes=1.0),
            lambda artifact: artifact["cold_snapshot"].update(physical_footprint_bytes="1"),
        )
        for mutate in cases:
            with self.subTest(mutate=mutate), self.repository() as directory:
                root = Path(directory)
                evidence = self.valid_evidence(root)
                self._mutate_resource_cycle(evidence, root, lambda artifact, run: mutate(artifact))
                run = evidence["office_fixtures"][0]["packaged_run"]
                with self.assertRaises(MODULE.AcceptanceEvidenceError):
                    MODULE.verify_resource_cycle(root, run, "linux-x86_64", evidence["office_fixtures"][0]["input_sha256"], "Office fixture 0")

    def test_office_cold_rss_delta_keeps_existing_budget(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            run = evidence["office_fixtures"][0]["packaged_run"]
            evidence["office_fixtures"][0]["packaged_run"].update(
                cold_rss_bytes=100_000_000,
                after_close_rss_bytes=100_000_000 + 196_608 * 1024,
            )
            def sync_budget(artifact, run):
                cold = run["cold_rss_bytes"]
                warm = run["after_close_rss_bytes"]
                final = warm + 100
                for key, value in (("cold_snapshot", cold), ("warm_snapshot", warm), ("final_snapshot", final)):
                    artifact[key]["rss_bytes"] = value
                    artifact[key]["physical_footprint_bytes"] = value
                for index, cycle in enumerate(artifact["cycles"]):
                    value = final if index == len(artifact["cycles"]) - 1 else warm
                    cycle["office"]["snapshot"]["rss_bytes"] = value
                    cycle["office"]["snapshot"]["physical_footprint_bytes"] = value
            self._mutate_resource_cycle(evidence, root, sync_budget)
            self.write_evidence(root, evidence)
            MODULE.verify(root)
        self.assert_rejected(
            lambda evidence: evidence["office_fixtures"][0]["packaged_run"].update(
                cold_rss_bytes=100_000_000,
                after_close_rss_bytes=100_000_000 + 196_608 * 1024 + 1,
            )
        )

    def test_resource_cycle_keeps_separate_cold_and_warm_inclusive_budgets(self) -> None:
        for cold_delta, warm_delta in ((191 * 1024 * 1024, 10 * 1024 * 1024),
                                      (196_608 * 1024, 65_536 * 1024)):
            with self.subTest(cold_delta=cold_delta, warm_delta=warm_delta), self.repository() as directory:
                root = Path(directory)
                evidence = self.valid_evidence(root)
                def boundary(artifact, run):
                    cold = run["cold_rss_bytes"]
                    warm = cold + cold_delta
                    final = warm + warm_delta
                    run["after_close_rss_bytes"] = warm
                    for key, value in (("warm_snapshot", warm), ("final_snapshot", final)):
                        artifact[key].update(rss_bytes=value, physical_footprint_bytes=value)
                    for index, cycle in enumerate(artifact["cycles"]):
                        value = final if index == len(artifact["cycles"]) - 1 else warm
                        cycle["office"]["snapshot"].update(rss_bytes=value, physical_footprint_bytes=value)
                self._mutate_resource_cycle(evidence, root, boundary)
                self.write_evidence(root, evidence)
                MODULE.verify(root)

    def test_resource_cycle_rejects_replayed_obsolete_generation(self) -> None:
        with self.repository() as directory:
            root = Path(directory)
            evidence = self.valid_evidence(root)
            def replay(artifact, run):
                for cycle in artifact["cycles"][:2]:
                    cycle["opened_generations"].append({"session_id": "obsolete", "generation": 9})
                    cycle["closed_generations"].append({"session_id": "obsolete", "generation": 9, "close_ms": 50})
            self._mutate_resource_cycle(evidence, root, replay)
            self.write_evidence(root, evidence)
            with self.assertRaises(MODULE.AcceptanceEvidenceError):
                MODULE.verify(root)
