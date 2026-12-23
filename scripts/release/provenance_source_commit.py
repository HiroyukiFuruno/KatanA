from __future__ import annotations

from provenance_fixtures import HostEvidenceError, Path, legacy, module, provenance, subprocess, tempfile, unit_sha, unittest


class ActualSourceCommitBoundaryTests(unittest.TestCase):
    def test_unavailable_object_fails_and_genuine_same_source_docs_successor_passes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            environment = legacy().git_environment()
            def git(*args):
                return subprocess.run(["git", "-C", str(root), "-c", "user.name=Host Evidence Unit Test",
                                       "-c", "user.email=unit-test@example.invalid", *args],
                                      check=True, capture_output=True, text=True, env=environment).stdout.strip()
            (root / "Cargo.toml").write_text('[workspace]\n[workspace.package]\nversion="0.22.42"\n')
            lock = ""
            for name in sorted(legacy().RENDERER_PACKAGES):
                lock += f'[[package]]\nname="{name}"\nversion="0.1.0"\nsource="{legacy().CRATES_IO_SOURCE}"\nchecksum="{unit_sha(name)}"\n\n'
            (root / "Cargo.lock").write_text(lock)
            git("init", "-q")
            git("add", "Cargo.toml", "Cargo.lock")
            git("commit", "-q", "-m", "Synthetic unit fixture only")
            before = module("_unit_actual_source_builder", "record-generated-artifact-identity.py").source_identity(root)
            with self.assertRaisesRegex(HostEvidenceError, "commit object unavailable"):
                provenance(root, dict(before, source_commit="1"*40))
            (root / "docs").mkdir()
            (root / "docs/unit-note.md").write_text("synthetic unit fixture only\n")
            git("add", "docs/unit-note.md")
            git("commit", "-q", "-m", "Synthetic docs-only successor")
            self.assertNotEqual(git("rev-parse", "HEAD"), before["source_commit"])
            provenance(root, before)
            (root / "crates").mkdir()
            (root / "crates/source.rs").write_text("// synthetic unit fixture only\n")
            git("add", "crates/source.rs")
            git("commit", "-q", "-m", "Synthetic production-source successor")
            with self.assertRaises(HostEvidenceError):
                provenance(root, before)
