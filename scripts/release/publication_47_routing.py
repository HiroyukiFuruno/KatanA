from __future__ import annotations

from publication_47_fixtures import BRANCH, CAPABILITIES, CHANGE, HostEvidenceError, ROOT, VERSION, records, runpy, subprocess


class RoutingCases:
    def test_archive_rejects_any_main_spec_edit_including_duplicate_delta(self):
        active = self.root / "openspec/changes" / CHANGE
        archived = self.root / "openspec/changes/archive" / ("2026-11-01-" + CHANGE)
        archived.parent.mkdir(parents=True)
        active.rename(archived)
        (archived / "tasks.md").write_text("- [x] 1.1 Impl\n- [x] 6.7 Archive\n", encoding="utf-8")
        self.commit()
        records.verify_scope(self.root, self.source, VERSION)
        path = self.root / f"openspec/specs/{CAPABILITIES[0]}/spec.md"
        path.write_text(path.read_text(encoding="utf-8") + "\n### Requirement: New\n\nNew behavior.\n", encoding="utf-8")
        self.commit()
        with self.assertRaisesRegex(HostEvidenceError, "main spec must remain unchanged"):
            records.verify_scope(self.root, self.source, VERSION)

    def test_route_selection_is_exact(self):
        selector = ROOT / "scripts/release/select-pr-readiness-mode.sh"
        for branch, version, expected in ((BRANCH, VERSION, "post-release-evidence"),
                (BRANCH + "-extra", VERSION, "pr-bootstrap"), (BRANCH, "0.22.46", "pr-bootstrap"),
                ("release/v0.22.47", VERSION, "pr-bootstrap")):
            result = subprocess.run(["bash", str(selector), branch, version, "pr-bootstrap"],
                                    check=True, capture_output=True, text=True)
            self.assertEqual(expected, result.stdout.strip())

    def test_workflow_preserves_normal_release_and_exact_record_routes(self):
        helper = runpy.run_path(str(ROOT / "scripts/release/test-release-flow-contract.py"))
        workflow = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        route = helper["run_readiness_routing"]
        self.assertEqual([VERSION, "--post-release-evidence"], route(workflow, BRANCH))
        for branch in ("release/v0.22.47", BRANCH + "-extra"):
            self.assertEqual([VERSION, "--pr-bootstrap"], route(workflow, branch))

    def test_other_branches_and_post_release_modes_cannot_bypass_scope_guard(self):
        source = (ROOT / "scripts/release/check-pr-ready.sh").read_text(encoding="utf-8")
        guard = source.split("# 5. Version increment or published-release guard\n", 1)[1].split(
            'if [[ "$RELEASE_CONTROL_ONLY_REQUESTED" == "true" ]]; then', 1)[0]
        for branch, mode, accepted in ((BRANCH, "post-release-evidence", True),
                                       (BRANCH + "-extra", "post-release-evidence", False),
                                       (BRANCH, "post-release-host", False),
                                       (BRANCH, "post-release-automated", False),
                                       ("release/v0.22.47", "pr-bootstrap", True)):
            script = (f'TARGET_VERSION="{VERSION}"\nCURRENT_BRANCH="{branch}"\n'
                      f'TASK_GATE_MODE="{mode}"\nerror() {{ :; }}\n' + guard)
            result = subprocess.run(["bash", "-c", script], capture_output=True, text=True)
            self.assertEqual(accepted, result.returncode == 0, (branch, mode))
