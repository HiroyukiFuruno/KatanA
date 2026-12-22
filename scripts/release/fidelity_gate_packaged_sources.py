from __future__ import annotations

from fidelity_gate_fixtures import EVIDENCE, MODULE, Path, json, mock, subprocess


class PackagedSourcesCases:
    def test_packaged_host_always_runs_host_schema_acceptance_evidence(self) -> None:
        with self.repository(self.completed_required_tasks()) as directory:
            root = Path(directory)
            with mock.patch.object(
                MODULE, "run_acceptance_evidence_checker", return_value=0
            ) as acceptance_checker:
                result, output = self.run_gate(root, mode="packaged-host")
        self.assertEqual(result, 0, output)
        acceptance_checker.assert_called_once_with(root, host_scope=True, phase="prepublish")

    def test_packaged_host_allows_only_fixed_future_tasks_before_evidence(self) -> None:
        self.assertSetEqual(
            MODULE.PACKAGED_HOST_ALLOWED,
            MODULE.SOURCE_UPSTREAM_DEFERRED
            | set(MODULE.SOURCE_HOST_IMPLEMENTATION_MARKERS)
            | MODULE.SOURCE_POST_PUBLICATION,
        )
        tasks = self.required_tasks_with_pending(*MODULE.PACKAGED_HOST_ALLOWED)
        with self.repository(tasks) as directory:
            root = Path(directory)
            with mock.patch.object(
                MODULE, "run_acceptance_evidence_checker", return_value=0
            ) as acceptance_checker:
                result, output = self.run_gate(root, mode="packaged-host")
        self.assertEqual(result, 0, output)
        acceptance_checker.assert_called_once_with(root, host_scope=True, phase="prepublish")

    def test_packaged_host_rejects_source_phase_pending_evidence(self) -> None:
        tasks = self.required_tasks_with_pending("1.6")
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="packaged-host")
        self.assertNotEqual(result, 0)
        self.assertIn("1.6", output)

    def test_packaged_host_requires_markers_and_actual_acceptance(self) -> None:
        tasks = self.completed_required_tasks().replace("- [x] 3.9 complete\n", "")
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="packaged-host")
        self.assertNotEqual(result, 0)
        self.assertIn("3.9", output)

        with self.repository(self.completed_required_tasks()) as directory:
            result, output = self.run_gate(Path(directory), mode="packaged-host")
        self.assertNotEqual(result, 0)
        self.assertIn("acceptance evidence", output)

    def test_packaged_host_rejects_physical_budget_breach_when_rss_is_within_budget(self) -> None:
        with self.repository(self.completed_required_tasks(), with_evidence=True, with_host_actions=True) as directory:
            root = Path(directory)
            evidence_path = root / "openspec" / "changes" / MODULE.CHANGE_NAME / "evidence" / "document-acceptance-v0.22.42.json"
            evidence = json.loads(evidence_path.read_text(encoding="utf-8"))
            run = evidence["office_fixtures"][0]["packaged_run"]
            artifact_path = root / run["resource_cycle_artifact"]
            artifact = json.loads(artifact_path.read_text(encoding="utf-8"))
            cold = 300_000_000
            warm = cold + 196_608 * 1024 + 1
            for key, value in (("cold_snapshot", cold), ("warm_snapshot", warm), ("final_snapshot", warm)):
                artifact[key]["physical_footprint_bytes"] = value
            for cycle in artifact["cycles"]:
                cycle["office"]["snapshot"]["physical_footprint_bytes"] = warm
            artifact_path.write_text(json.dumps(artifact), encoding="utf-8")
            run["resource_cycle_sha256"] = EVIDENCE.sha256_bytes(artifact_path.read_bytes())
            evidence_path.write_text(json.dumps(evidence), encoding="utf-8")
            result, output = self.run_gate(root, mode="strict")
        self.assertNotEqual(result, 0)
        self.assertIn("physical footprint", output)

    def test_existing_strict_modes_do_not_require_source_markers(self) -> None:
        tasks = "".join(
            f"- [x] {task_id} complete\n" for task_id in sorted(MODULE.CRITICAL_REQUIRED)
        )
        for mode in ("strict", "release-artifact-pending", "post-release-evidence"):
            with self.subTest(mode=mode):
                with self.repository(tasks) as directory:
                    root = Path(directory)
                    with mock.patch.object(
                        MODULE, "run_acceptance_evidence_checker", return_value=0
                    ) as acceptance_checker:
                        result, output = self.run_gate(root, mode=mode)
                self.assertEqual(result, 0, output)
                acceptance_checker.assert_called_once_with(root)

    def test_packaged_host_scope_is_limited_to_packaged_host(self) -> None:
        with self.repository(self.completed_required_tasks()) as directory:
            root = Path(directory)
            completed = subprocess.CompletedProcess([], 0, stdout="", stderr="")
            with mock.patch.object(
                MODULE.subprocess, "run", return_value=completed
            ) as run:
                result = MODULE.run_acceptance_evidence_checker(root, host_scope=True)
                self.assertEqual(result, 0)
                packaged_command = run.call_args.args[0]
                self.assertEqual(packaged_command[-4:], ["--scope", "katana-host", "--phase", "prepublish"])
                self.assertIn("document-host-acceptance-v0.22.42.json", " ".join(packaged_command))

                result = MODULE.run_acceptance_evidence_checker(root)
                self.assertEqual(result, 0)
                legacy_command = run.call_args.args[0]
                self.assertNotIn("--scope", legacy_command)

    def test_post_release_host_uses_packaged_host_scope(self) -> None:
        with self.repository(self.completed_required_tasks()) as directory:
            root = Path(directory)
            completed = subprocess.CompletedProcess([], 0, stdout="", stderr="")
            with mock.patch.object(
                MODULE.subprocess, "run", return_value=completed
            ) as run:
                result = MODULE.run_acceptance_evidence_checker(root, host_scope=True, phase="postpublication")
        self.assertEqual(result, 0)
        command = run.call_args.args[0]
        self.assertEqual(command[-4:], ["--scope", "katana-host", "--phase", "postpublication"])
        self.assertIn("document-host-published-acceptance-v0.22.42.json", " ".join(command))
