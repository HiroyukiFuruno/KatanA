from __future__ import annotations

from fidelity_gate_fixtures import MODULE, Path, tempfile


class RepositoryCases:
    def repository(
        self,
        tasks: str | None,
        *,
        archive_names: tuple[str, ...] = (),
        with_evidence: bool = False,
        with_host_actions: bool = False,
    ) -> tempfile.TemporaryDirectory[str]:
        directory = tempfile.TemporaryDirectory()
        root = Path(directory.name)
        if tasks is not None:
            active = root / "openspec" / "changes" / MODULE.CHANGE_NAME
            active.mkdir(parents=True)
            (active / "tasks.md").write_text(tasks, encoding="utf-8")
        for archive_name in archive_names:
            archived = root / "openspec" / "changes" / "archive" / archive_name
            archived.mkdir(parents=True)
            (archived / "tasks.md").write_text(
                tasks or self.completed_required_tasks(), encoding="utf-8"
            )
        if with_evidence:
            evidence_parent = (
                root / "openspec" / "changes" / MODULE.CHANGE_NAME
                if tasks is not None
                else root / "openspec" / "changes" / "archive" / archive_names[0]
            )
            self.write_valid_evidence(
                root,
                evidence_parent=evidence_parent,
                with_host_actions=with_host_actions,
            )
        return directory
