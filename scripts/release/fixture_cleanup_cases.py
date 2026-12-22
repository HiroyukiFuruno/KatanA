from __future__ import annotations

import os
import shutil
import stat
from pathlib import Path
import tempfile
from fixture_outputs import _remove_readonly_fixture_file


class ReadonlyCleanupCases:
    def test_readonly_cleanup_rejects_writable_files_and_directories(self) -> None:
        root = Path(tempfile.mkdtemp(prefix="katana-readonly-cleanup-boundary-"))
        try:
            writable = root / "writable"
            writable.write_bytes(b"fixture")
            directory = root / "directory"
            directory.mkdir()
            error = PermissionError(13, "permission denied", str(writable))
            error.winerror = 5
            exc_info = (type(error), error, None)

            with self.assertRaises(PermissionError):
                _remove_readonly_fixture_file(os.unlink, writable, exc_info, root)
            with self.assertRaises(PermissionError):
                _remove_readonly_fixture_file(os.unlink, directory, exc_info, root)
        finally:
            shutil.rmtree(root)

    def test_readonly_cleanup_callback_unlinks_owned_file_and_rejects_boundaries(self) -> None:
        root = Path(tempfile.mkdtemp(prefix="katana-readonly-cleanup-callback-"))
        outside = Path(tempfile.mkdtemp(prefix="katana-readonly-cleanup-outside-"))
        resolved_root = root.resolve()
        try:
            owned = root / "owned"
            owned.write_bytes(b"fixture")
            owned.chmod(owned.stat().st_mode & ~stat.S_IWUSR)
            access_denied = PermissionError(13, "permission denied", str(owned))
            access_denied.winerror = 5
            exc_info = (type(access_denied), access_denied, None)
            _remove_readonly_fixture_file(os.unlink, owned, exc_info, resolved_root)
            self.assertFalse(owned.exists())

            external = outside / "external"
            external.write_bytes(b"keep")
            external.chmod(external.stat().st_mode & ~stat.S_IWUSR)
            with self.assertRaises(PermissionError):
                _remove_readonly_fixture_file(os.unlink, external, exc_info, resolved_root)
            self.assertTrue(external.exists())

            target = outside / "target"
            target.write_bytes(b"keep")
            target.chmod(target.stat().st_mode & ~stat.S_IWUSR)
            link = root / "link"
            link.symlink_to(target)
            with self.assertRaises(PermissionError):
                _remove_readonly_fixture_file(os.unlink, link, exc_info, resolved_root)
            self.assertTrue(link.is_symlink())
            self.assertTrue(target.exists())

            owned.write_bytes(b"keep")
            owned.chmod(owned.stat().st_mode & ~stat.S_IWUSR)
            wrong_error = ValueError("different error")
            with self.assertRaises(ValueError):
                _remove_readonly_fixture_file(
                    os.unlink, owned, (type(wrong_error), wrong_error, None), resolved_root
                )
            with self.assertRaises(PermissionError):
                _remove_readonly_fixture_file(os.rmdir, owned, exc_info, resolved_root)
            self.assertTrue(owned.exists())
        finally:
            if (root / "link").is_symlink():
                (root / "link").unlink()
            for path in (root / "owned", outside / "external", outside / "target"):
                if path.exists():
                    path.chmod(path.stat().st_mode | stat.S_IWRITE)
            shutil.rmtree(root)
            shutil.rmtree(outside)
