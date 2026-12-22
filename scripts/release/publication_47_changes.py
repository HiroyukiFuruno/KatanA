from __future__ import annotations

from publication_47_fixtures import BRANCH, CANONICAL_FILES, CAPABILITIES, CHANGE, HOST_ACCEPTANCE, HOST_FILES, HostEvidenceError, Path, ROOT, VERSION, assert_delta_sync, git, host_controller, json, patch, records, repository, tempfile


class ChangesCases:
    def test_all_published_delta_capabilities_are_in_exact_scope_and_synced(self):
        assert_delta_sync(self, ROOT)

    def test_sync_check_accepts_active_or_archive_and_rejects_missing_or_duplicate(self):
        assert_delta_sync(self, self.root)
        active = self.root / "openspec/changes" / CHANGE
        archived = self.root / "openspec/changes/archive" / ("2026-11-02-" + CHANGE)
        archived.parent.mkdir(parents=True)
        active.rename(archived)
        self.commit()
        assert_delta_sync(self, self.root)
        archived.rename(active)
        self.commit()
        (active / "specs" / CAPABILITIES[0] / "spec.md").rename(active / "missing-spec.md")
        with self.assertRaises(AssertionError):
            assert_delta_sync(self, self.root)
        (active / "missing-spec.md").rename(active / "specs" / CAPABILITIES[0] / "spec.md")
        import shutil
        shutil.copytree(active, archived)
        with self.assertRaises(AssertionError):
            assert_delta_sync(self, self.root)
        active.rename(active.with_name("missing-change"))
        archived.rename(archived.with_name("missing-archive"))
        with self.assertRaises(AssertionError):
            assert_delta_sync(self, self.root)

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        repository(self.root, "v0.22.47")
        git(self.root, "config", "core.autocrlf", "false")
        for name in ("Cargo.toml", "Cargo.lock"):
            path = self.root/name
            path.write_bytes(path.read_bytes().replace(b"\r\n", b"\n"))
        self.write(f"openspec/changes/{CHANGE}/tasks.md", "- [x] 1.1 Impl\n- [ ] 6.7 Archive\n")
        self.write(f"openspec/changes/{CHANGE}/proposal.md", "Published proposal\n")
        for cap in CAPABILITIES:
            self.write(f"openspec/changes/{CHANGE}/specs/{cap}/spec.md",
                       "## ADDED Requirements\n\n### Requirement: New\n\nNew behavior.\n")
            self.write(f"openspec/specs/{cap}/spec.md",
                       "## Purpose\n\nPurpose.\n\n## Requirements\n\n### Requirement: Old\n\nOld behavior.\n\n### Requirement: New\n\nNew behavior.\n")
        for name in ("check-openspec-task-phase.py", "check-openspec-task-completion.py"):
            self.write("scripts/release/" + name, (ROOT / "scripts/release" / name).read_text(encoding="utf-8"))
        self.commit()
        self.source = git(self.root, "rev-parse", "HEAD")
        self.write("evidence/releases/v0.22.47/publication.md", "Published metadata\n")
        self.commit()

    def tearDown(self):
        self.temp.cleanup()

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")

    def commit(self):
        git(self.root, "add", ".")
        git(self.root, "commit", "-q", "-m", "test")

    def test_exact_route_and_published_source_scope(self):
        records.validate_route(BRANCH, VERSION, records.REPOSITORY)
        for branch, version in ((BRANCH + "-extra", VERSION), (BRANCH, "0.22.46"),
                                ("release/v0.22.45-public-release-evidence", VERSION)):
            with self.assertRaises(HostEvidenceError):
                records.validate_route(branch, version, records.REPOSITORY)
        changed, tasks = records.verify_scope(self.root, self.source, VERSION)
        self.assertEqual(changed, ["evidence/releases/v0.22.47/publication.md"])
        self.assertEqual(set(tasks), {CHANGE})
        self.write("Cargo.lock", "modified source")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "production tree"):
            records.verify_scope(self.root, self.source, VERSION)

    def test_exact_v47_record_paths_survive_archive_and_reject_unknown_names(self):
        allowed = HOST_FILES | CANONICAL_FILES
        self.assertEqual(len(allowed), 15)
        for name in allowed:
            self.assertTrue(records.allowed_path(name, set(), VERSION))
            self.assertFalse(records.allowed_path(name, set(), "0.22.46"))
            self.write(name, "synthetic unit record\n")
        self.commit()
        records.verify_scope(self.root, self.source, VERSION)
        records.verify_v47_record_inventory(self.root)
        active = self.root / "openspec/changes" / CHANGE
        archived = self.root / "openspec/changes/archive" / ("2026-11-02-" + CHANGE)
        archived.parent.mkdir(parents=True)
        active.rename(archived)
        (archived / "tasks.md").write_text("- [x] 1.1 Impl\n- [x] 6.7 Archive\n", encoding="utf-8")
        self.commit()
        records.verify_scope(self.root, self.source, VERSION)
        self.write("evidence/releases/v0.22.47/document-host/unknown.json", "unknown\n")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "outside exact"):
            records.verify_scope(self.root, self.source, VERSION)

    def test_missing_committed_v47_record_is_rejected(self):
        for name in HOST_FILES | CANONICAL_FILES:
            self.write(name, "synthetic unit record\n")
        self.commit()
        records.verify_v47_record_inventory(self.root)
        (self.root / next(iter(HOST_FILES))).unlink()
        git(self.root, "add", "-u")
        git(self.root, "commit", "-q", "-m", "unit remove record")
        with self.assertRaisesRegex(HostEvidenceError, "complete v47 host"):
            records.verify_v47_record_inventory(self.root)

    def test_records_can_follow_verified_controller_without_relabelling_published_source(self):
        git(self.root, "switch", "-c", "release/unit-controller", self.source)
        self.write("scripts/release/postpublication_controller_scope.py", "unit approved controller\n")
        self.commit()
        selected = git(self.root, "rev-parse", "HEAD")
        with patch.object(host_controller, "PUBLISHED_SOURCE", self.source):
            binding = host_controller.verify_controller(self.root, self.source, selected)
            self.write(HOST_ACCEPTANCE, json.dumps({"controller":binding}))
            self.write("evidence/releases/v0.22.47/publication.md", "actual records unit\n")
            self.commit()
            changed, _tasks = records.verify_scope(self.root, self.source, VERSION)
            self.assertIn("scripts/release/postpublication_controller_scope.py", changed)
            self.assertEqual(binding["published_source"], self.source)
            self.assertEqual(binding["controller_commit"], selected)
            self.write("scripts/release/postpublication_controller_scope.py", "later unapproved controller\n")
            self.commit()
            with self.assertRaisesRegex(HostEvidenceError, "differs from selected controller"):
                records.verify_scope(self.root, self.source, VERSION)

    def test_unsynced_published_main_spec_is_rejected(self):
        path = self.root / f"openspec/specs/{CAPABILITIES[0]}/spec.md"
        path.write_text(path.read_text(encoding="utf-8").replace("### Requirement: New\n\nNew behavior.\n", ""), encoding="utf-8")
        self.commit()
        source = git(self.root, "rev-parse", "HEAD")
        with self.assertRaisesRegex(HostEvidenceError, "already contain its delta"):
            records.verify_scope(self.root, source, VERSION)

    def test_records_paths_are_ignored_by_release_trigger_without_ignoring_assets(self):
        workflow = (ROOT / ".github/workflows/build-and-release.yml").read_text(encoding="utf-8")
        trigger = workflow.split("  pull_request:\n", 1)[1].split("  push:\n", 1)[0]
        self.assertIn("      - 'evidence/**'", trigger)
        self.assertIn("      - 'openspec/**'", trigger)
        self.assertNotIn("      - 'assets/**'", trigger)
        self.assertTrue(all(name.startswith("evidence/") for name in HOST_FILES | CANONICAL_FILES))
        self.assertFalse(records.allowed_path("assets/reference/sample-diagrams-top.png", set(), VERSION))

    def test_staged_change_hidden_by_unstaged_reversal_is_rejected(self):
        path = self.root / "Cargo.lock"
        original = path.read_bytes()
        path.write_bytes(b"unauthorized staged change\n")
        git(self.root, "add", "Cargo.lock")
        path.write_bytes(original)
        with self.assertRaises(HostEvidenceError):
            records.verify_scope(self.root, self.source, VERSION)
