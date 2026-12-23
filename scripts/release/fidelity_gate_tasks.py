from __future__ import annotations

from fidelity_gate_fixtures import MODULE, Path, contextlib, io, mock


class TasksCases:
    def run_gate(self, root: Path, version: str = "0.22.42", mode: str = "strict") -> tuple[int, str]:
        output = io.StringIO()
        with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
            try:
                result = MODULE.verify(version, mode, root)
            except (MODULE.GateError, OSError) as error:
                print(f"ERROR: document-fidelity release gate: {error}")
                result = 1
        return result, output.getvalue()

    def test_missing_tasks_fails_closed(self) -> None:
        with self.repository(None) as directory:
            result, output = self.run_gate(Path(directory))
        self.assertNotEqual(result, 0)
        self.assertIn("expected exactly one archived", output)

    def test_required_incomplete_tasks_fail_strict_artifact_and_postrelease(self) -> None:
        tasks = self.completed_required_tasks().replace("- [x] 4.4 complete", "- [/] 4.4 acceptance")
        with self.repository(tasks) as directory:
            for mode in ("strict", "release-artifact-pending", "post-release-evidence"):
                result, output = self.run_gate(Path(directory), mode=mode)
                self.assertNotEqual(result, 0, mode)
                self.assertIn("4.4", output, mode)

    def test_bootstrap_allows_only_explicit_pending_evidence(self) -> None:
        tasks = self.completed_required_tasks()
        tasks = tasks.replace("- [x] 1.2 complete", "- [/] 1.2 upstream evidence")
        tasks = tasks.replace("- [x] 4.17 complete", "- [ ] 4.17 runner evidence")
        with self.repository(tasks) as directory:
            result, _ = self.run_gate(Path(directory), mode="pr-bootstrap")
        self.assertEqual(result, 0)

        tasks = tasks + "- [ ] 9.1 future task\n"
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="pr-bootstrap")
        self.assertNotEqual(result, 0)
        self.assertIn("9.1", output)

    def test_source_allows_only_fixed_phase_evidence_and_upstream_deferral(self) -> None:
        self.assertSetEqual(MODULE.SOURCE_UPSTREAM_DEFERRED, {"3.2"})
        self.assertDictEqual(
            MODULE.SOURCE_HOST_IMPLEMENTATION_MARKERS,
            {
                "3.3": "3.9",
                "3.4": "3.10",
                "3.5": "3.11",
                "3.6": "3.12",
                "3.7": "3.13",
                "5.1": "5.4",
            },
        )
        self.assertSetEqual(
            MODULE.SOURCE_EVIDENCE_GENERATION,
            {
                "1.2",
                "1.6",
                "4.3",
                "4.4",
                "4.5",
                "4.7",
                "4.11",
                "4.12",
                "4.13",
                "4.15",
                "4.23",
                "5.2",
                "6.2",
            },
        )
        self.assertSetEqual(
            MODULE.SOURCE_POST_PUBLICATION, {"4.8", "4.9", "5.3", "6.3"}
        )
        tasks = self.required_tasks_with_pending(*MODULE.SOURCE_ALLOWED)
        with self.repository(tasks) as directory:
            with mock.patch.object(
                MODULE, "run_acceptance_evidence_checker"
            ) as acceptance_checker:
                result, output = self.run_gate(Path(directory), mode="source")
        self.assertEqual(result, 0, output)
        acceptance_checker.assert_not_called()
