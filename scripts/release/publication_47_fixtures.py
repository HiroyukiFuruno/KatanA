"""v47 の公開後記録だけを公開ソースと証跡へ結び付ける。"""

from pathlib import Path
import copy
import json
import runpy
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from document_host_io import HostEvidenceError
import future_publication_records as records
from generated_asset_identity import assets_for, file_digest
from generated_identity_fixtures import bundle, git, repository
from published_git_source import git_source_identity
from v047_evidence_paths import HOST_FILES, CANONICAL_FILES, HOST_RECEIPT, HOST_MANIFESTS
from v047_evidence_paths import HOST_ACCEPTANCE
import document_host_controller as host_controller

ROOT = Path(__file__).resolve().parents[2]
VERSION = "0.22.47"
BRANCH = "release/v0.22.47-public-release-evidence"
CHANGE = "v0-22-47-katana-contained-fixes"
CAPABILITIES = ("tab-group-dialog-interaction", "multi-format-document-preview", "generated-release-identity", "release-ci-integrity", "canonical-diagram-reference", "oss-repository-security", "auto-update", "workspace-shell")


def assert_delta_sync(test, root):
    changes = root / "openspec/changes"
    active = changes / CHANGE
    archives = [path for path in (changes / "archive").glob("*-" + CHANGE)
                if path.is_dir() and records.archive_change((path.relative_to(root) / "tasks.md").as_posix(), VERSION)]
    locations = ([active] if active.is_dir() else []) + archives
    test.assertEqual(len(locations), 1, "exactly one active or archived change is required")
    deltas = {path.parent.name: path for path in (locations[0] / "specs").glob("*/spec.md")}
    test.assertEqual(set(deltas), set(records.POLICIES[VERSION][CHANGE]))
    for capability, path in deltas.items():
        delta = path.read_text(encoding="utf-8").removeprefix("## ADDED Requirements\n").strip()
        main = (root / "openspec/specs" / capability / "spec.md").read_text(encoding="utf-8")
        test.assertEqual(main.count(delta), 1, capability)
