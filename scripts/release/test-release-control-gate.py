#!/usr/bin/env python3

from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import textwrap
import unittest


ROOT = Path(__file__).resolve().parent
CHECKER = ROOT / "check-pr-ready.sh"
CLASSIFIER = ROOT / "classify-release-change.py"
BRANCH_VERSION = ROOT / "extract-release-branch-version.sh"
MODE_SELECTOR = ROOT / "select-pr-readiness-mode.sh"
VERSION_GUARD = ROOT / "check-version-increment.sh"
WORKFLOW = """name: Release
on:
  pull_request:
    paths-ignore:
      - '.github/**'
      - 'scripts/**'
  push:
    tags: ['v*']
"""


class ReleaseControlGateTests(unittest.TestCase):
    def test_audit_ignore_addition_is_control_only_but_other_workflow_edits_are_not(self):
        path = ".github/workflows/build-and-release.yml"
        self.write(path, WORKFLOW.replace("    paths-ignore:\n", "    paths-ignore:\n      - 'deny.toml'\n"))
        self.git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qam", "exclude audit configuration from publication")
        result = subprocess.run(["python3", str(self.root / "scripts/release/classify-release-change.py"), "--base", self.base, "--head", self.rev(), "--root", str(self.root)], capture_output=True, text=True, check=True)
        self.assertIn("release_control_only=true", result.stdout)
        self.write(path, WORKFLOW.replace("    paths-ignore:\n", "    paths-ignore:\n      - 'deny.toml'\n").replace("tags: ['v*']", "tags: ['*']"))
        self.git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qam", "modify release trigger")
        result = subprocess.run(["python3", str(self.root / "scripts/release/classify-release-change.py"), "--base", self.base, "--head", self.rev(), "--root", str(self.root)], capture_output=True, text=True, check=True)
        self.assertIn("release_control_only=false", result.stdout)

    def test_control_only_workflow_uses_current_version_for_old_branch(self):
        workflow = (ROOT.parent.parent / ".github/workflows/release-readiness.yml").read_text()
        selection = workflow.split('          RELEASE_CONTROL_ONLY: ${{ steps.release_scope.outputs.release_control_only }}\n        run: |\n', 1)[1].split('\n          if [[ "${GITHUB_HEAD_REF}" == release/v0.22.42', 1)[0]
        for control_only, expected in (("true", "1.2.3"), ("false", "1.2.2")):
            with self.subTest(control_only=control_only):
                result = subprocess.run(["bash", "-c", selection + '\nprintf "%s" "$version"'], cwd=self.root,
                                        env=os.environ | {"GITHUB_HEAD_REF": "release/v1.2.2-ca", "RELEASE_CONTROL_ONLY": control_only},
                                        capture_output=True, text=True, check=True)
                self.assertEqual(result.stdout, expected)

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.git("init", "-q", "-b", "master")
        self.write("Cargo.toml", "[package]\nname = \"fixture\"\nversion = \"1.2.3\"\nedition = \"2021\"\n")
        self.write("src/lib.rs", "pub fn fixture() {}\n")
        subprocess.run(["cargo", "generate-lockfile"], cwd=self.root, check=True,
                       capture_output=True, text=True)
        self.write(".github/workflows/build-and-release.yml", WORKFLOW)
        self.write("CHANGELOG.md", "# Changelog\n\n## [1.2.3]\n\n## [1.2.2]\n")
        release = self.root / "scripts/release"
        release.mkdir(parents=True)
        for source in (CHECKER, ROOT / "resolve-readiness-target.sh", CLASSIFIER, BRANCH_VERSION, MODE_SELECTOR, VERSION_GUARD):
            shutil.copy2(source, release / source.name)
        self.write("scripts/release/preflight.sh", "#!/usr/bin/env bash\nexit 0\n")
        (self.root / "scripts/release/preflight.sh").chmod(0o755)
        self.commit("base")
        self.base = self.rev()
        self.write(".github/validation.txt", "control-only\n")
        self.commit("control change")
        self.head = self.rev()
        self.event = self.root / "event.json"
        self.event.write_text(json.dumps({"pull_request": {"base": {"sha": self.base}, "head": {"sha": self.head}}}), encoding="utf-8")
        fake_bin = self.root / "bin"
        fake_bin.mkdir()
        self.gh = fake_bin / "gh"
        self.gh.write_text("#!/usr/bin/env bash\nprintf '%s\\n' \"${FAKE_RELEASE_STATE}\"\n", encoding="utf-8")
        self.gh.chmod(0o755)
        cargo = fake_bin / "cargo"
        cargo.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
        cargo.chmod(0o755)
        self.environment = {
            "PATH": f"{fake_bin}:{os.environ['PATH']}",
            "GITHUB_ACTIONS": "true",
            "GITHUB_EVENT_NAME": "pull_request",
            "GITHUB_EVENT_PATH": str(self.event),
            "GITHUB_HEAD_REF": "dependabot/control-only",
            "RELEASE_BASE_SHA": self.base,
            "RELEASE_HEAD_SHA": self.head,
            "KATANA_RELEASE_REPO": "fixture/repo",
            "FAKE_RELEASE_STATE": "v1.2.3 draft=false prerelease=false",
        }

    def tearDown(self):
        self.temporary.cleanup()

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True, text=True)

    def write(self, path, content):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")

    def commit(self, message):
        self.git("add", ".")
        self.git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", message)

    def rev(self):
        return self.git("rev-parse", "HEAD").stdout.strip()

    def check(self, environment=None):
        env = self.environment | (environment or {})
        return subprocess.run(["zsh", "-f", str(self.root / "scripts/release/check-pr-ready.sh"), "1.2.3", "--release-control-only"],
                              cwd=self.root, env=env, capture_output=True, text=True)

    def test_release_control_only_passes_with_matching_event_and_latest_release(self):
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_control_only_accepts_older_release_branch_with_current_published_version(self):
        result = self.check({"GITHUB_HEAD_REF": "release/v1.2.2-ca-task-372"})
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_full_workflow_route_accepts_older_release_branch(self):
        workflow = (ROOT.parent.parent / ".github/workflows/release-readiness.yml").read_text()
        script = workflow.split('          RELEASE_CONTROL_ONLY: ${{ steps.release_scope.outputs.release_control_only }}\n        run: |\n', 1)[1].split('\n      - name:', 1)[0]
        env = self.environment | {"GITHUB_HEAD_REF": "release/v1.2.2-ca-task-372", "RELEASE_CONTROL_ONLY": "true", "ZDOTDIR": str(self.root)}
        result = subprocess.run(["bash", "-e", "-c", textwrap.dedent(script)], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("Verified release-control-only change uses the published target version", result.stdout)

    def test_ci_branch_requires_verified_control_scope(self):
        env = {"GITHUB_HEAD_REF": "release/ci-macos-local-343"}
        result = self.check(env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotEqual(self.check(env | {"RELEASE_HEAD_SHA": self.base}).returncode, 0)
        self.assertNotEqual(self.check({"GITHUB_HEAD_REF": "release/ci-"}).returncode, 0)
        bad = subprocess.run(["zsh", "-f", "scripts/release/check-pr-ready.sh", "1.2.3",
                              "--post-release-evidence"], cwd=self.root, env=self.environment | env,
                             capture_output=True, text=True)
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn("does not follow release", bad.stderr + bad.stdout)

    def test_normal_release_rejects_older_branch_version(self):
        env = self.environment | {"GITHUB_HEAD_REF": "release/v1.2.2-ca-task-372"}
        result = subprocess.run(["zsh", "-f", str(self.root / "scripts/release/check-pr-ready.sh"), "1.2.3", "--post-release-evidence"], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Branch version", result.stderr)

    def test_release_control_only_rejects_event_sha_mismatch(self):
        result = self.check({"RELEASE_HEAD_SHA": self.base})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("do not match the pull_request event", result.stderr)

    def test_release_control_only_falls_back_to_next_version_check_before_publication(self):
        result = self.check({"FAKE_RELEASE_STATE": "v1.2.2 draft=false prerelease=false"})
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_release_control_only_rejects_old_or_skipped_target(self):
        for latest in ("v1.2.1", "v1.2.4"):
            with self.subTest(latest=latest):
                result = self.check({"FAKE_RELEASE_STATE": f"{latest} draft=false prerelease=false"})
                self.assertNotEqual(result.returncode, 0)

    def test_release_control_only_rejects_draft_or_prerelease_latest(self):
        for state in ("v1.2.2 draft=true prerelease=false", "v1.2.2 draft=false prerelease=true"):
            with self.subTest(state=state):
                result = self.check({"FAKE_RELEASE_STATE": state})
                self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
