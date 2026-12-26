#!/usr/bin/env python3
"""Test the published-version lane at the PR readiness entry point."""

import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import textwrap
import unittest


SOURCE = Path(__file__).resolve().parent
OWNER = "yukiyukiyukihiro/KatanA"
BASE_BRANCH = "master"
BRANCH = "fix/github-owner-rename-20261225"
WORKFLOW = ".github/workflows/build-and-release.yml"
BEFORE = "if: github.actor == 'HiroyukiFuruno'\nif: github.actor == 'HiroyukiFuruno'\n"
AFTER = BEFORE.replace("github.actor == 'HiroyukiFuruno'", "github.actor_id == '58550284'")


class MaintenanceScopeTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.git("init", "-qb", BASE_BRANCH)
        for path in (
            "check-maintenance-scope.py", "check-pr-ready.sh", "classify-release-change.py",
            "resolve-readiness-target.sh", "select-pr-readiness-mode.sh",
        ):
            self.write(f"scripts/release/{path}", (SOURCE / path).read_text(), executable=path.endswith(".sh"))
        self.write("scripts/release/preflight.sh", '#!/bin/sh\nprintf "preflight-ran:%s:%s\\n" "$1" "$KATANA_OPENSPEC_TASK_GATE"\n', executable=True)
        self.write("bin/cargo", "#!/bin/sh\nexit 0\n", executable=True)
        self.write("bin/gh", '#!/bin/sh\nprintf "%s\\n" "$FIXTURE_RELEASE"\n', executable=True)
        self.write("Cargo.toml", '[workspace.package]\nversion = "1.2.3"\nrepository = "https://github.com/HiroyukiFuruno/KatanA"\n')
        self.write("CHANGELOG.md", "## [1.2.3]\n")
        self.write(WORKFLOW, BEFORE)
        self.base = self.commit("base")
        self.git("switch", "-qc", BRANCH)
        self.write("crates/example/src/lib.rs", "pub fn fixture() {}\n")
        self.head = self.commit("maintenance")
        self.repo = {"id": 1181564363, "full_name": OWNER, "owner": {"id": 58550284}}

    def git(self, *args):
        return subprocess.check_output(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", *args],
                                       cwd=self.root, stderr=subprocess.PIPE).decode().strip()

    def commit(self, message):
        self.git("add", ".")
        self.git("commit", "-qm", message)
        return self.git("rev-parse", "HEAD")

    def write(self, name, contents, executable=False):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
        if executable:
            path.chmod(0o755)

    def check(self, branch=BRANCH, head_repo=None, published="v1.2.3 draft=false prerelease=false",
              mismatched_head=False, event="pull_request"):
        path = self.root / ".git" / "test-event.json"
        path.write_text(json.dumps({
            "repository": self.repo,
            "pull_request": {
                "base": {"ref": BASE_BRANCH, "repo": self.repo, "sha": self.base},
                "head": {"ref": branch, "repo": head_repo or self.repo, "sha": self.head},
            },
        }))
        return subprocess.run(
            ["zsh", "-f", "scripts/release/check-pr-ready.sh", "1.2.3", "--maintenance"],
            cwd=self.root, text=True, capture_output=True,
            env=os.environ | {
                "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}", "ZDOTDIR": str(self.root),
                "FIXTURE_RELEASE": published,
                "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": event, "GITHUB_EVENT_PATH": str(path),
                "GITHUB_REPOSITORY": OWNER, "GITHUB_HEAD_REF": branch,
                "RELEASE_BASE_SHA": self.base, "RELEASE_HEAD_SHA": self.base if mismatched_head else self.head,
            },
        )

    def test_valid_same_owner_migration_runs_full_preflight(self):
        path = self.root / "Cargo.toml"
        self.write("Cargo.toml", path.read_text().replace("HiroyukiFuruno/KatanA", OWNER))
        self.write(WORKFLOW, AFTER)
        self.head = self.commit("same owner and unchanged version")
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("preflight-ran:1.2.3:pr-bootstrap", result.stdout)

    def test_readiness_workflow_routes_approved_branch_to_full_preflight(self):
        self.run_workflow(BRANCH, "false")

    def test_ci_only_maintenance_still_checks_maintenance_scope(self):
        self.run_workflow("fix/maintenance-ci", "true")

    def run_workflow(self, branch, control_only):
        self.check(branch=branch)
        workflow = (SOURCE.parents[1] / ".github/workflows/release-readiness.yml").read_text()
        entry = workflow.split("          RELEASE_CONTROL_ONLY: ", 1)[1]
        run = entry.split("\n        run: |\n", 1)[1].split("\n      - name:", 1)[0]
        event = self.root / ".git" / "test-event.json"
        result = subprocess.run(
            ["bash", "-e", "-c", textwrap.dedent(run)], cwd=self.root, text=True, capture_output=True,
            env=os.environ | {
                "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}", "ZDOTDIR": str(self.root),
                "FIXTURE_RELEASE": "v1.2.3 draft=false prerelease=false",
                "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "pull_request",
                "GITHUB_EVENT_PATH": str(event), "GITHUB_REPOSITORY": OWNER,
                "GITHUB_HEAD_REF": branch, "RELEASE_CONTROL_ONLY": control_only,
                "RELEASE_BASE_SHA": self.base, "RELEASE_HEAD_SHA": self.head,
            },
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("preflight-ran:1.2.3:pr-bootstrap", result.stdout)

    def test_exact_merge_ref_tests_current_base_without_rewriting_head(self):
        self.git("switch", "-q", BASE_BRANCH)
        self.write("base-update.txt", "base advance")
        self.base = self.commit("advance base")
        self.git("merge", "--no-ff", "--no-edit", BRANCH)
        result = self.check(branch="fix/maintenance-ci")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("preflight-ran", result.stdout)

    def test_wrong_event_branch_fork_and_sha_never_run_preflight(self):
        for kwargs in (
            {"branch": "release/v1.2.3"}, {"event": "workflow_dispatch"},
            {"head_repo": self.repo | {"id": 2}}, {"mismatched_head": True},
        ):
            with self.subTest(kwargs=kwargs):
                result = self.check(**kwargs)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("preflight-ran", result.stdout)

    def test_unrelated_checkout_is_rejected(self):
        self.write("unrelated.txt", "not the event head")
        self.commit("third revision")
        self.assertNotEqual(self.check().returncode, 0)

    def test_previous_unpublished_draft_and_prerelease_versions_fail(self):
        for state in ("v1.2.2 draft=false prerelease=false", "v1.2.3 draft=true prerelease=false",
                      "v1.2.3 draft=false prerelease=true"):
            with self.subTest(state=state):
                self.assertIn("latest stable release", self.check(published=state).stderr)

    def test_cannot_change_release_workflow_beyond_the_identity(self):
        self.write(WORKFLOW, AFTER + "publish: true\n")
        self.head = self.commit("change publication behavior")
        self.assertIn("same-owner migration", self.check().stderr)

    def test_cannot_change_version_inputs(self):
        self.write("CHANGELOG.md", "## [1.2.3]\nreplaced published notes\n")
        self.head = self.commit("change published notes")
        self.assertIn("existing release validation", self.check().stderr)

    def test_cannot_change_manifest_beyond_repository_url(self):
        path = self.root / "Cargo.toml"
        self.write("Cargo.toml", path.read_text().replace("HiroyukiFuruno/KatanA", OWNER) + 'license = "MIT"\n')
        self.head = self.commit("change manifest")
        self.assertIn("only the workspace repository URL", self.check().stderr)

    def test_cannot_modify_this_gate_under_maintenance(self):
        self.write(".github/workflows/release-readiness.yml", "name: changed\n")
        self.head = self.commit("change readiness workflow")
        self.assertIn("existing release validation", self.check().stderr)

    def test_archived_maintenance_rechecks_the_actual_event_and_checkout(self):
        self.assertEqual(self.check().returncode, 0)
        event = self.root / ".git" / "test-event.json"
        env = os.environ | {
            "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "pull_request",
            "GITHUB_EVENT_PATH": str(event), "GITHUB_REPOSITORY": OWNER,
            "GITHUB_HEAD_REF": BRANCH, "RELEASE_CONTROL_ONLY": "false",
            "RELEASE_BASE_SHA": self.base, "RELEASE_HEAD_SHA": self.head,
            "KATANA_ARCHIVED_MAINTENANCE": "true", "PYTHONPATH": str(SOURCE),
        }
        script = "from archive_51 import archived_maintenance; assert archived_maintenance('0.22.52')"
        def run(**updates):
            return subprocess.run(["python3", "-B", "-c", script], cwd=self.root,
                                  env=env | updates, capture_output=True, text=True)

        result = run()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotEqual(run(GITHUB_EVENT_NAME="push").returncode, 0)
        self.assertNotEqual(run(GITHUB_HEAD_REF="fix/maintenance-other").returncode, 0)
        self.assertNotEqual(run(RELEASE_HEAD_SHA=self.base).returncode, 0)
        self.assertNotEqual(run(KATANA_ARCHIVED_MAINTENANCE="false").returncode, 0)
        self.write("scripts/release/archive_51.py", "invalid")
        self.head = self.commit("touch archive check")
        self.assertIn("existing release validation", self.check().stderr)


if __name__ == "__main__":
    unittest.main()
