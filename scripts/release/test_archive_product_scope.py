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
        workflow = Path(".github/workflows/build-and-release.yml")
        workflow.parent.mkdir(parents=True)
        workflow.write_text("on:\n  pull_request:\n    paths-ignore:\n      - 'scripts/**'\n")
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

    def test_followup_ci_must_preserve_the_merged_archive(self):
        base = git("rev-parse", "HEAD").decode().strip()
        workflow = Path("scripts/ci/example.py")
        workflow.parent.mkdir(parents=True)
        workflow.write_text("print(1)\n")
        self.commit()
        with self.assertRaises(ValueError):
            verify_records(self.source)
        self.assertEqual(verify_records(self.source, archived_base=base), self.archive / "tasks.md")
        for path in (SPEC, self.archive / "tasks.md", self.archive / "new.md"):
            path.write_text("altered")
            self.commit()
            with self.assertRaises(ValueError):
                verify_records(self.source, archived_base=base)
            if path.name == "new.md":
                break
            path.write_bytes(git("show", f"{base}:{path}"))
            self.commit()

    def test_consecutive_ci_followups_use_original_archive(self):
        workflow = Path("scripts/ci/example.py")
        workflow.parent.mkdir(parents=True)
        for generation in range(3):
            base = git("rev-parse", "HEAD").decode().strip()
            workflow.write_text(f"print({generation})\n")
            self.commit()
            self.assertEqual(verify_records(self.source, archived_base=base), self.archive / "tasks.md")

    def test_prior_archive_edit_is_not_ci_maintenance(self):
        (self.archive / "extra.md").write_text("unexpected")
        self.commit()
        with self.assertRaises(ValueError):
            verify_records(self.source, archived_base=git("rev-parse", "HEAD").decode().strip())

    def test_intervening_product_change_is_not_an_archive(self):
        Path("Cargo.lock").write_text("new")
        self.commit()
        with self.assertRaises(ValueError):
            verify_records(self.source, archived_base=git("rev-parse", "HEAD").decode().strip())

    def test_reverted_product_change_does_not_hide_a_non_ci_merge(self):
        product = Path("Cargo.lock")
        product.write_text("unexpected")
        self.commit()
        product.unlink()
        Path("scripts").mkdir()
        Path("scripts/check.py").write_text("print(1)\n")
        self.commit()
        with self.assertRaisesRegex(ValueError, "non-CI"):
            verify_records(self.source, archived_base=git("rev-parse", "HEAD").decode().strip())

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
