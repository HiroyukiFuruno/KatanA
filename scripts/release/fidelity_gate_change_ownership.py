from __future__ import annotations

from fidelity_gate_fixtures import MODULE, Path


class ChangeOwnershipCases:
    def test_owner_source_task_cannot_be_removed(self) -> None:
        tasks = self.completed_required_tasks().replace("- [x] 2.6 complete\n", "")
        for mode in ("source", "packaged-host", "strict"):
            with self.subTest(mode=mode):
                with self.repository(tasks) as directory:
                    result, output = self.run_gate(Path(directory), mode=mode)
                self.assertNotEqual(result, 0)
                self.assertIn("2.6", output)

    def test_pending_office_performance_evidence_only_allows_draft(self) -> None:
        tasks = "".join(
            f"- [x] {task_id} complete\n"
            for task_id in sorted(MODULE.CRITICAL_REQUIRED - {"4.23"})
        ) + "- [ ] 4.23 native Office performance evidence\n"
        with self.repository(tasks, with_evidence=True) as directory:
            root = Path(directory)
            result, _ = self.run_gate(root, mode="pr-bootstrap")
            self.assertEqual(result, 0)
            for mode in ("strict", "release-artifact-pending", "post-release-evidence"):
                result, output = self.run_gate(root, mode=mode)
                self.assertNotEqual(result, 0, mode)
                self.assertIn("4.23", output, mode)

    def test_office_performance_task_cannot_be_removed(self) -> None:
        tasks = "".join(
            f"- [x] {task_id} complete\n"
            for task_id in sorted(MODULE.CRITICAL_REQUIRED - {"4.23"})
        )
        with self.repository(tasks, with_evidence=True) as directory:
            for mode in ("pr-bootstrap", "strict", "release-artifact-pending", "post-release-evidence"):
                result, output = self.run_gate(Path(directory), mode=mode)
                self.assertNotEqual(result, 0, mode)
                self.assertIn("critical release task IDs are missing", output, mode)
                self.assertIn("4.23", output, mode)

    def test_completed_tasks_pass(self) -> None:
        for mode in (
            "strict",
            "release-artifact-pending",
            "post-release-evidence",
        ):
            with self.repository(
                self.completed_required_tasks(),
                with_evidence=True,
                with_host_actions=mode in {"packaged-host", "post-release-host"},
            ) as directory:
                result, output = self.run_gate(Path(directory), mode=mode)
            self.assertEqual(result, 0, (mode, output))

    def test_completed_host_tasks_do_not_turn_legacy_json_into_host_acceptance(self) -> None:
        for mode in ("packaged-host", "post-release-host"):
            with self.subTest(mode=mode), self.repository(self.completed_required_tasks(), with_evidence=True, with_host_actions=True) as directory:
                result, output = self.run_gate(Path(directory), mode=mode)
                self.assertNotEqual(result, 0, output)
                self.assertIn("acceptance evidence", output)

    def test_completed_tasks_without_evidence_fail_closed(self) -> None:
        for mode in ("strict", "packaged-host", "post-release-host"):
            with self.subTest(mode=mode):
                with self.repository(self.completed_required_tasks()) as directory:
                    result, output = self.run_gate(Path(directory), mode=mode)
                self.assertNotEqual(result, 0)
                self.assertIn("acceptance evidence", output)

    def test_other_versions_are_unchanged(self) -> None:
        with self.repository(None) as directory:
            result, _ = self.run_gate(Path(directory), version="0.22.41", mode="unknown")
        self.assertEqual(result, 0)

    def test_unknown_mode_fails_closed_for_bound_version(self) -> None:
        with self.repository(self.completed_required_tasks()) as directory:
            result, output = self.run_gate(Path(directory), mode="unknown")
        self.assertNotEqual(result, 0)
        self.assertIn("unsupported", output)

    def test_unique_archive_fallback_passes_and_ambiguous_fallback_fails(self) -> None:
        archive_name = f"2026-10-01-{MODULE.CHANGE_NAME}"
        with self.repository(None, archive_names=(archive_name,), with_evidence=True) as directory:
            result, _ = self.run_gate(Path(directory))
        self.assertEqual(result, 0)

        with self.repository(
            None,
            archive_names=(archive_name, f"2026-10-02-{MODULE.CHANGE_NAME}"),
        ) as directory:
            result, output = self.run_gate(Path(directory))
        self.assertNotEqual(result, 0)
        self.assertIn("found 2", output)

    def test_v_prefixed_bound_version_uses_the_gate(self) -> None:
        with self.repository(self.completed_required_tasks(), with_evidence=True) as directory:
            result, _ = self.run_gate(Path(directory), version="v0.22.42")
        self.assertEqual(result, 0)

    def test_active_directory_without_tasks_fails_closed(self) -> None:
        with self.repository(None) as directory:
            active = Path(directory) / "openspec" / "changes" / MODULE.CHANGE_NAME
            active.mkdir(parents=True)
            result, output = self.run_gate(Path(directory))
        self.assertNotEqual(result, 0)
        self.assertIn("active change tasks file is missing", output)

    def test_archived_directory_without_tasks_fails_closed(self) -> None:
        archive_name = f"2026-10-01-{MODULE.CHANGE_NAME}"
        with self.repository(None, archive_names=()) as directory:
            archived = Path(directory) / "openspec" / "changes" / "archive" / archive_name
            archived.mkdir(parents=True)
            result, output = self.run_gate(Path(directory))
        self.assertNotEqual(result, 0)
        self.assertIn("archived change tasks file is missing", output)

    def test_empty_or_truncated_tasks_fail_closed(self) -> None:
        for tasks in ("", "- [x] 1.2 only\n"):
            with self.repository(tasks) as directory:
                result, output = self.run_gate(Path(directory))
            self.assertNotEqual(result, 0)
            self.assertIn("critical release task IDs are missing", output)
