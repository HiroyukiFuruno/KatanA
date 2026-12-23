"""Process-local prepared Cargo fixture roots; never cache test results."""

from __future__ import annotations

import os
import shutil
import stat
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from fixture_cache import (
    MAX_ENTRIES, PreparedFixtureBuildCache, _CACHE, _callback_identity, _identity,
    _prepare_git_fixture, _prepare_git_fixture_alt, prepared_fixture,
)
from fixture_cleanup_cases import ReadonlyCleanupCases
from fixture_outputs import (
    MAX_SCAN_DEPTH, MAX_SCAN_ENTRIES, _apply_runtime_deletions, _clear_runtime_outputs,
    _profile_outputs, _remove_owned_fixture_tree, _remove_readonly_fixture_file,
)


class PreparedFixtureBuildCacheTests(ReadonlyCleanupCases, unittest.TestCase):
    def setUp(self) -> None:
        self.cache = PreparedFixtureBuildCache()

    def tearDown(self) -> None:
        self.cache.close()

    def test_entry_limit_is_bounded(self) -> None:
        cache = PreparedFixtureBuildCache(max_entries=1)
        try:
            with cache.lease("one", _prepare_git_fixture):
                pass
            with self.assertRaisesRegex(RuntimeError, "entry limit"):
                with cache.lease("two", _prepare_git_fixture):
                    pass
        finally:
            cache.close()

    def test_close_removes_readonly_git_loose_objects(self) -> None:
        with self.cache.lease("one", _prepare_git_fixture):
            pass
        root = self.cache._entries["one"][0]
        loose_objects = [
            path
            for path in (root / ".git/objects").glob("*/*")
            if path.is_file()
        ]
        self.assertTrue(loose_objects)
        for path in loose_objects:
            path.chmod(path.stat().st_mode & ~stat.S_IWUSR)

        self.cache.close()

        self.assertFalse(root.exists())

    def test_nested_lease_is_rejected_even_with_reentrant_lock(self) -> None:
        with self.cache.lease("one", _prepare_git_fixture):
            with self.assertRaisesRegex(RuntimeError, "nested"):
                with self.cache.lease("two", _prepare_git_fixture):
                    pass

    def test_source_drift_and_callback_drift_fail_closed(self) -> None:
        with self.assertRaisesRegex(RuntimeError, "source changed"):
            with self.cache.lease("one", _prepare_git_fixture) as root:
                (root / "Cargo.lock").write_text("version = 3\n", encoding="utf-8")
        with self.cache.lease("two", _prepare_git_fixture):
            pass
        with self.assertRaisesRegex(RuntimeError, "callback changed"):
            with self.cache.lease("two", _prepare_git_fixture_alt):
                pass

    def test_profile_symlink_never_deletes_external_file(self) -> None:
        outside = Path(tempfile.mkdtemp(prefix="katana-profile-outside-"))
        try:
            with self.cache.lease("one", _prepare_git_fixture):
                pass
            root = self.cache._entries["one"][0]
            target = root / "target"
            target.mkdir()
            external = outside / "outside.profraw"
            external.write_bytes(b"keep")
            (target / "linked.profraw").symlink_to(external)
            with self.assertRaisesRegex(RuntimeError, "profile output"):
                with self.cache.lease("one", _prepare_git_fixture):
                    pass
            self.assertEqual((outside / "outside.profraw").read_bytes(), b"keep")
        finally:
            shutil.rmtree(outside)

    def test_target_symlink_never_deletes_external_inventory(self) -> None:
        outside = Path(tempfile.mkdtemp(prefix="katana-inventory-outside-"))
        try:
            with self.cache.lease("one", _prepare_git_fixture):
                pass
            root = self.cache._entries["one"][0]
            external = outside / "inventory"
            external.mkdir()
            (external / "keep.json").write_text("keep", encoding="utf-8")
            (root / "target").symlink_to(external, target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError, "target directory"):
                with self.cache.lease("one", _prepare_git_fixture):
                    pass
            self.assertTrue((external / "keep.json").is_file())
        finally:
            shutil.rmtree(outside)

    def test_child_directory_symlink_and_scan_limit_fail_closed(self) -> None:
        outside = Path(tempfile.mkdtemp(prefix="katana-target-outside-"))
        try:
            with self.cache.lease("one", _prepare_git_fixture):
                pass
            root = self.cache._entries["one"][0]
            target = root / "target"
            target.mkdir()
            (target / "linked").symlink_to(outside, target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError, "symlink directory"):
                with self.cache.lease("one", _prepare_git_fixture):
                    pass
            (target / "linked").unlink()
            (target / "one.profraw").write_bytes(b"profile")
            (target / "two.profraw").write_bytes(b"profile")
            with patch("fixture_outputs.MAX_SCAN_ENTRIES", 1):
                with self.assertRaisesRegex(RuntimeError, "entry limit"):
                    with self.cache.lease("one", _prepare_git_fixture):
                        pass
        finally:
            shutil.rmtree(outside)

    def test_missing_toolchain_identity_is_rejected(self) -> None:
        with patch("fixture_cache.environment_identity",
                   return_value={"cargo": None, "rustc": "rustc", "environment": {}}):
            with self.assertRaisesRegex(RuntimeError, "toolchain identity"):
                with self.cache.lease("tool", _prepare_git_fixture):
                    pass


if __name__ == "__main__":
    unittest.main()
