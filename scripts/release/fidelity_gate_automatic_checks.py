from __future__ import annotations

from fidelity_gate_fixtures import MODULE, Path, SCRIPT, mock, os, subprocess, tempfile


class AutomaticChecksCases:
    def test_git_fixture_init_isolated_from_inherited_git_environment(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            clean_environment = {
                key: value for key, value in os.environ.items() if not key.startswith("GIT_")
            }
            for index, inherited_vars in enumerate((
                ("GIT_DIR",),
                ("GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR"),
            )):
                with self.subTest(inherited=inherited_vars):
                    caller = root / f"caller-{index}"
                    caller.mkdir()
                    metadata = root / f"caller-metadata-{index}"
                    subprocess.run(
                        ["git", "init", "--separate-git-dir", str(metadata), "-q", str(caller)],
                        check=True,
                        env=clean_environment,
                    )
                    inherited = {"GIT_DIR": str(metadata)}
                    if len(inherited_vars) > 1:
                        inherited.update(
                            {
                                "GIT_WORK_TREE": str(caller),
                                "GIT_COMMON_DIR": str(metadata),
                            }
                        )
                    config = metadata / "config"
                    before_config = config.read_bytes()
                    before_status = subprocess.run(
                        [
                            "git",
                            "--git-dir",
                            str(metadata),
                            "--work-tree",
                            str(caller),
                            "status",
                            "--porcelain=v1",
                        ],
                        check=True,
                        capture_output=True,
                        env=clean_environment,
                    ).stdout
                    error = None
                    try:
                        with mock.patch.dict(os.environ, {**clean_environment, **inherited}, clear=True):
                            with self.repository(
                                self.completed_required_tasks(), with_evidence=True
                            ) as fixture_dir:
                                fixture = Path(fixture_dir)
                                self.assertTrue((fixture / ".git").is_dir())
                    except Exception as caught:
                        error = caught
                    after_status = subprocess.run(
                        [
                            "git",
                            "--git-dir",
                            str(metadata),
                            "--work-tree",
                            str(caller),
                            "status",
                            "--porcelain=v1",
                        ],
                        check=True,
                        capture_output=True,
                        env=clean_environment,
                    ).stdout
                    self.assertEqual(config.read_bytes(), before_config)
                    self.assertEqual(after_status, before_status)
                    if error is not None:
                        raise error

    def write_automatic_approval(self, root: Path) -> Path:
        path = MODULE.task_file(root).parent / "evidence" / "release-goal-2026-10-24.ja.md"
        path.parent.mkdir(parents=True, exist_ok=True)
        original = SCRIPT.parents[2] / "openspec/changes" / MODULE.CHANGE_NAME / "evidence/release-goal-2026-10-24.ja.md"
        path.write_bytes(original.read_bytes())
        return path

    def test_automatic_modes_do_not_consume_manual_document_manifests(self) -> None:
        for mode in ("automated-release", "post-release-automated"):
            with self.subTest(mode=mode), self.repository(self.required_tasks_with_pending(*MODULE.SOURCE_ALLOWED)) as directory:
                root = Path(directory)
                self.write_automatic_approval(root)
                self.assertFalse(MODULE.tasks_evidence_path(root).exists())
                self.assertFalse(MODULE.tasks_evidence_path(root, host_scope=True).exists())
                self.assertEqual(MODULE.verify("0.22.42", mode, root), 0)

    def test_automatic_release_rejects_missing_or_changed_approval(self) -> None:
        with self.repository(self.completed_required_tasks()) as directory:
            root = Path(directory)
            with self.assertRaisesRegex(MODULE.GateError, "approval is missing"):
                MODULE.verify_automated_approval(root)
            path = self.write_automatic_approval(root)
            path.write_bytes(path.read_bytes()+b"changed")
            with self.assertRaisesRegex(MODULE.GateError, "approval text changed"):
                MODULE.verify_automated_approval(root)

    def test_automatic_release_does_not_allow_unknown_new_tasks(self) -> None:
        with self.repository(self.completed_required_tasks()+"- [ ] 7.99 unknown requirement\n") as directory:
            root = Path(directory)
            self.write_automatic_approval(root)
            self.assertNotEqual(MODULE.verify("0.22.42", "automated-release", root), 0)

    def completed_required_tasks(self) -> str:
        task_ids = MODULE.CRITICAL_REQUIRED | set(
            MODULE.SOURCE_HOST_IMPLEMENTATION_MARKERS.values()
        )
        return "".join(f"- [x] {task_id} complete\n" for task_id in sorted(task_ids))

    def required_tasks_with_pending(self, *task_ids: str) -> str:
        tasks = self.completed_required_tasks()
        for task_id in task_ids:
            tasks = tasks.replace(
                f"- [x] {task_id} complete", f"- [/] {task_id} pending"
            )
        return tasks
