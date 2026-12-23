from __future__ import annotations

from fidelity_gate_fixtures import MODULE, Path, mock


class PostreleaseCases:
    def test_post_release_host_allows_only_upstream_task_and_implemented_pairs(self) -> None:
        self.assertSetEqual(
            MODULE.POST_RELEASE_HOST_ALLOWED,
            MODULE.SOURCE_UPSTREAM_DEFERRED
            | set(MODULE.SOURCE_HOST_IMPLEMENTATION_MARKERS),
        )
        self.assertFalse(
            MODULE.POST_RELEASE_HOST_ALLOWED & MODULE.SOURCE_POST_PUBLICATION
        )
        self.assertFalse(
            MODULE.POST_RELEASE_HOST_ALLOWED & MODULE.SOURCE_EVIDENCE_GENERATION
        )

        tasks = self.required_tasks_with_pending(*MODULE.POST_RELEASE_HOST_ALLOWED)
        with self.repository(tasks, with_evidence=True, with_host_actions=True) as directory:
            with mock.patch.object(MODULE, "run_acceptance_evidence_checker", return_value=0) as acceptance_checker:
                result, output = self.run_gate(Path(directory), mode="post-release-host")
                acceptance_checker.assert_called_once_with(Path(directory), host_scope=True, phase="postpublication")
        self.assertEqual(result, 0, output)

    def test_post_release_host_requires_implementation_markers_for_mixed_tasks(self) -> None:
        tasks = self.required_tasks_with_pending(*MODULE.POST_RELEASE_HOST_ALLOWED)
        tasks = tasks.replace("- [x] 3.9 complete\n", "")
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="post-release-host")
        self.assertNotEqual(result, 0)
        self.assertIn("3.9", output)

    def test_post_release_host_rejects_evidence_and_post_publication_tasks(self) -> None:
        for task_id in ("1.2", "4.3", "4.8", "4.9", "5.3", "6.3", "9.1"):
            with self.subTest(task_id=task_id):
                tasks = self.required_tasks_with_pending(
                    *MODULE.POST_RELEASE_HOST_ALLOWED, task_id
                )
                if f"- [/] {task_id} pending\n" not in tasks:
                    tasks += f"- [ ] {task_id} pending\n"
                with self.repository(tasks) as directory:
                    result, output = self.run_gate(
                        Path(directory), mode="post-release-host"
                    )
                self.assertNotEqual(result, 0)
                self.assertIn(task_id, output)

    def test_source_rejects_incomplete_or_missing_host_implementation_markers(self) -> None:
        for task_id, marker in MODULE.SOURCE_HOST_IMPLEMENTATION_MARKERS.items():
            with self.subTest(task_id=task_id, marker=marker):
                tasks = self.required_tasks_with_pending(task_id, marker)
                with self.repository(tasks) as directory:
                    result, output = self.run_gate(Path(directory), mode="source")
                self.assertNotEqual(result, 0)
                self.assertIn(marker, output)

        tasks = self.required_tasks_with_pending("3.3").replace(
            "- [x] 3.9 complete\n", ""
        )
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="source")
        self.assertNotEqual(result, 0)
        self.assertIn("3.9", output)

        tasks = self.required_tasks_with_pending("3.3").replace(
            "- [x] 3.9 complete\n", "- [x] 3.14 unknown marker\n"
        )
        with self.repository(tasks) as directory:
            result, output = self.run_gate(Path(directory), mode="source")
        self.assertNotEqual(result, 0)
        self.assertIn("3.9", output)
