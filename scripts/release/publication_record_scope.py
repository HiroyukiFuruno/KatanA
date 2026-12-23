from __future__ import annotations

from publication_record_fixtures import HostEvidenceError, Path, ROOT, git, records, repository, subprocess, tempfile, unittest


class RecordsScopeTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        repository(self.root)
        self.originals = {}
        for change, capability in records.CHANGES.items():
            last = "3.6" if capability == "update-storage-preflight" else "3.5"
            content = f"- [x] 1.1 Implement exact behavior\n- [ ] {last} Archive and cleanup\n"
            self.originals[change] = content
            self.write(f"openspec/changes/{change}/tasks.md", content)
            self.write(f"openspec/changes/{change}/proposal.md", "Published requirement\n")
            self.write(f"openspec/changes/{change}/specs/{capability}/spec.md",
                       "## ADDED Requirements\n\n### Requirement: Exact behavior\n\nThe product SHALL retain its contract.\n")
        for name in ("check-openspec-task-phase.py", "check-openspec-task-completion.py"):
            self.write("scripts/release/" + name, (ROOT / "scripts/release" / name).read_text(encoding="utf-8"))
        self.commit()
        self.source = git(self.root, "rev-parse", "HEAD")
        self.write(records.EVIDENCE + "publication.md", "Synthetic unit metadata only\n")
        self.commit()

    def tearDown(self):
        self.temporary.cleanup()

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def commit(self):
        git(self.root, "add", ".")
        git(self.root, "commit", "-q", "-m", "Synthetic records unit change")

    def test_exact_route_and_active_phase_do_not_require_guessed_source(self):
        records.validate_route(records.BRANCH, records.VERSION, records.REPOSITORY)
        for branch, version, repository_name in ((records.BRANCH + "-extra", records.VERSION, records.REPOSITORY),
                (records.BRANCH, "0.22.44", records.REPOSITORY), (records.BRANCH, records.VERSION, "other/repo")):
            with self.assertRaises(HostEvidenceError):
                records.validate_route(branch, version, repository_name)
        changed, tasks = records.verify_scope(self.root, self.source)
        self.assertEqual(changed, [records.EVIDENCE + "publication.md"])
        self.assertEqual(set(tasks), set(records.CHANGES))
        selector = ROOT / "scripts/release/select-pr-readiness-mode.sh"
        for requested, expected in (("pr-bootstrap", "post-release-evidence"), ("", "post-release-evidence"),
                                     ("strict", "strict")):
            result = subprocess.run(["bash", str(selector), records.BRANCH, records.VERSION, requested],
                                    check=True, capture_output=True, text=True)
            self.assertEqual(expected, result.stdout.strip())
        result = subprocess.run(["bash", str(selector), "release/v0.22.45", records.VERSION, "pr-bootstrap"],
                                check=True, capture_output=True, text=True)
        self.assertEqual("pr-bootstrap", result.stdout.strip())

    def test_archive_and_spec_sync_preserve_original_file_and_task_text(self):
        for change, capability in records.CHANGES.items():
            active = self.root / "openspec/changes" / change
            archive = self.root / "openspec/changes/archive" / ("2026-11-01-" + change)
            archive.parent.mkdir(parents=True, exist_ok=True)
            active.rename(archive)
            (archive / "tasks.md").write_text(self.originals[change].replace("[ ]", "[x]"))
            delta = (archive / "specs" / capability / "spec.md").read_text()
            self.write(f"openspec/specs/{capability}/spec.md",
                       "## Purpose\n\nPublished requirement.\n\n## Requirements\n" + delta.removeprefix("## ADDED Requirements\n"))
        self.commit()
        _, tasks = records.verify_scope(self.root, self.source)
        self.assertTrue(all("/archive/2026-11-01-" in path for path in tasks.values()))
        path = next(iter(tasks.values()))
        self.write(path, (self.root / path).read_text().replace("exact behavior", "different behavior"))
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "ID/text"):
            records.verify_scope(self.root, self.source)

    def test_pending_task_content_edit_duplicate_archive_and_bad_date_are_rejected(self):
        change = next(iter(records.CHANGES))
        active = f"openspec/changes/{change}/"
        for content in (self.originals[change].replace("[x] 1.1", "[ ] 1.1"),
                        self.originals[change] + "- [x] 9.9 Added task\n"):
            self.write(active + "tasks.md", content)
            self.commit()
            with self.assertRaises((HostEvidenceError, subprocess.CalledProcessError)):
                records.verify_scope(self.root, self.source)
        self.write(active + "tasks.md", self.originals[change])
        self.write(f"openspec/changes/archive/2026-11-01-{change}/tasks.md", self.originals[change])
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "exactly one"):
            records.verify_scope(self.root, self.source)
        with self.assertRaises(ValueError):
            records.archive_change(f"openspec/changes/archive/2026-02-30-{change}/tasks.md")

    def test_production_metadata_scope_and_dirty_untracked_files_are_rejected(self):
        self.write("Cargo.lock", "changed product input\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "production tree"):
            records.verify_scope(self.root, self.source)
        git(self.root, "restore", "--source", self.source, "--", "Cargo.lock")
        self.commit()
        self.write("untracked.txt", "unresolved\n")
        with self.assertRaisesRegex(HostEvidenceError, "committed"):
            records.verify_scope(self.root, self.source)
        (self.root / "untracked.txt").unlink()
        self.write(records.EVIDENCE + "arbitrary.json", "{}\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "exact v45"):
            records.verify_scope(self.root, self.source)

    def test_nonregular_evidence_and_changed_published_spec_are_rejected(self):
        path = self.root / records.EVIDENCE / "public-release.json"
        path.symlink_to("publication.md")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "nonregular"):
            records.verify_scope(self.root, self.source)

    def test_unrelated_source_changed_requirements_and_change_content_are_rejected(self):
        tree = git(self.root, "rev-parse", "HEAD^{tree}")
        unrelated = git(self.root, "commit-tree", tree, "-m", "Synthetic unrelated source")
        with self.assertRaises(subprocess.CalledProcessError):
            records.verify_scope(self.root, unrelated)
        capability = next(iter(records.CHANGES.values()))
        self.write(f"openspec/specs/{capability}/spec.md", "## Purpose\n\nSynthetic.\n\n## Requirements\n\nAltered requirement\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "spec sync"):
            records.verify_scope(self.root, self.source)
