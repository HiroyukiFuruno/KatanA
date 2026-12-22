"""記録専用判定の正常、製品混在、同期漏れと記録改変の検査。"""
from contextlib import chdir
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from archive_product_scope import CHANGE, SPEC, NEW_SPEC, git, verified_specs, verify_records


class ArchiveProductScope(unittest.TestCase):
    def commit(self):
        git("add", ".")
        git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
            "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

    def setUp(self):
        self.enterContext(chdir(self.enterContext(TemporaryDirectory())))
        git("init", "-q")
        active = Path("openspec/changes") / CHANGE
        original = "### Requirement: 公開依存と品質基準\nold\n\n### Requirement: next\nstay\n"
        modified = "## MODIFIED Requirements\n\n### Requirement: 公開依存と品質基準\nnew\n"
        added = "## ADDED Requirements\n\n### Requirement: new\nadded\n"
        for path, data in ((SPEC, original), (active / SPEC.relative_to("openspec"), modified),
                           (active / NEW_SPEC.relative_to("openspec"), added),
                           (active / "tasks.md", "- [x] 2.5 done\n- [ ] 4.2 publish\n")):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(data)
        self.commit()
        self.source = git("rev-parse", "HEAD").decode().strip()
        self.archive = active.parent / "archive" / f"2026-12-22-{CHANGE}"
        self.archive.parent.mkdir()
        active.rename(self.archive)
        (self.archive / "tasks.md").write_text("- [x] 2.5 done\n- [x] 4.2 publish\n")
        NEW_SPEC.parent.mkdir(parents=True)
        existing, created = verified_specs(original, modified, added)
        self.assertEqual(existing, original.replace("old", "new"))
        SPEC.write_text(existing)
        NEW_SPEC.write_text(created)
        self.commit()

    def test_complete_archive(self):
        verify_records(self.source)

    def test_changes_outside_records(self):
        Path("Cargo.lock").write_text("unrelated\n")
        self.commit()
        with self.assertRaises(ValueError):
            verify_records(self.source)

    def test_only_completion_marks(self):
        for content in ("- [x] 2.5 done\n- [ ] 4.2 altered\n", "- [x] 4.2 publish\n"):
            (self.archive / "tasks.md").write_text(content)
            self.commit()
            with self.assertRaises(ValueError):
                verify_records(self.source)

    def test_unsynchronized_spec(self):
        SPEC.write_text("altered\n")
        self.commit()
        with self.assertRaises(ValueError):
            verify_records(self.source)


if __name__ == "__main__":
    unittest.main()
