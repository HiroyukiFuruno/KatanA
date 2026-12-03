#!/usr/bin/env python3

from __future__ import annotations

import subprocess
import tempfile
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parent
CLASSIFIER = ROOT / "classify-release-change.py"
WORKFLOW = """name: Release
on:
  pull_request:
    paths-ignore:
      - '**.md'
      - 'scripts/**'
      - '.github/**'
      - 'platforms/**'
  push:
    tags: ['v*']
"""


class ReleaseChangeClassificationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.git_run("init", "-q", "-b", "master")
        self.write(".github/workflows/build-and-release.yml", WORKFLOW)
        self.write("Cargo.toml", "[workspace]\n")
        self.write("src/lib.rs", "pub fn product() {}\n")
        self.commit("base")
        self.base = self.rev()

    def tearDown(self):
        self.temporary.cleanup()

    def git_run(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, check=True,
                              capture_output=True, text=True)

    def write(self, path, content):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")

    def commit(self, message):
        self.git_run("add", ".")
        self.git_run("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                 "commit", "-qm", message)

    def rev(self):
        return self.git_run("rev-parse", "HEAD").stdout.strip()

    def classify(self, head="HEAD"):
        result = subprocess.run(["python3", str(CLASSIFIER), "--base", self.base, "--head", head],
                                cwd=self.root, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def test_paths_ignored_change_is_non_published(self):
        self.write(".github/workflows/other.yml", "name: Check\n")
        self.commit("control change")
        self.assertEqual(self.classify(), "release_control_only=true")

    def test_product_mixed_with_ignored_change_is_not_non_published(self):
        self.write(".github/workflows/other.yml", "name: Check\n")
        self.write("src/lib.rs", "pub fn product() { panic!() }\n")
        self.commit("mixed change")
        self.assertEqual(self.classify(), "release_control_only=false")

    def test_version_change_is_not_non_published(self):
        self.write("Cargo.toml", "[workspace]\nresolver = \"2\"\n")
        self.commit("version input change")
        self.assertEqual(self.classify(), "release_control_only=false")

    def test_release_trigger_change_is_not_non_published(self):
        self.write(".github/workflows/build-and-release.yml", WORKFLOW.replace("tags: ['v*']", "tags: ['release-*']"))
        self.commit("release trigger change")
        self.assertEqual(self.classify(), "release_control_only=false")

    def test_action_pin_only_release_workflow_change_is_non_published(self):
        workflow = WORKFLOW.replace("name: Release", "name: Release\n- uses: example/action@old")
        self.write(".github/workflows/build-and-release.yml", workflow)
        self.commit("action pin")
        workflow = workflow.replace("example/action@old", "example/action@new")
        self.write(".github/workflows/build-and-release.yml", workflow)
        self.commit("action pin update")
        self.assertEqual(self.classify(), "release_control_only=true")

    def test_directory_pattern_does_not_match_directory_itself(self):
        self.write("foo", "product\n")
        self.commit("directory itself")
        self.assertEqual(self.classify(), "release_control_only=false")

    def test_checkout_tree_must_match_requested_head(self):
        self.write(".github/validation.txt", "first\n")
        self.commit("requested head")
        requested_head = self.rev()
        self.write(".github/validation.txt", "different checkout\n")
        self.commit("different checkout tree")
        self.assertEqual(self.classify(requested_head), "release_control_only=false")


if __name__ == "__main__":
    unittest.main()
