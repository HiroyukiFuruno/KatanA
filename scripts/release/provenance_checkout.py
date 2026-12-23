from __future__ import annotations

from provenance_fixtures import Path, digest, legacy, os, subprocess, tempfile, unittest


class CheckoutSourceBytesTests(unittest.TestCase):
    def test_actual_git_crlf_checkout_changes_source_identity_and_disabled_conversion_preserves_it(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            source = base / "source"
            source.mkdir()
            environment = legacy().git_environment()

            def git(directory, *args):
                return subprocess.run(["git", "-C", str(directory), "-c", "user.name=Host Evidence Unit Test",
                                       "-c", "user.email=unit-test@example.invalid",
                                       "-c", f"core.attributesFile={os.devnull}", *args],
                                      check=True, capture_output=True, text=True, env=environment)

            (source / "Cargo.toml").write_bytes(b'[workspace]\n')
            (source / "Cargo.lock").write_bytes(b'version = 4\n')
            git(source, "init", "-q")
            git(source, "config", "core.autocrlf", "false")
            git(source, "add", "Cargo.toml", "Cargo.lock")
            git(source, "commit", "-q", "-m", "Synthetic checkout bytes fixture")
            source_hash = legacy().source_tree_sha256(source)
            lock_hash = digest((source / "Cargo.lock").read_bytes())
            for convert in (True, False):
                target = base / str(convert)
                git(base, "clone", "--no-checkout", "--quiet", str(source), str(target))
                git(target, "config", "core.autocrlf", str(convert).lower())
                git(target, "read-tree", "--reset", "-u", "HEAD")
                self.assertEqual(git(target, "status", "--porcelain=v1").stdout, "")
                self.assertEqual(legacy().source_tree_sha256(target) == source_hash, not convert)
                self.assertEqual(digest((target / "Cargo.lock").read_bytes()) == lock_hash, not convert)

    def test_windows_release_sets_byte_policy_before_checkout(self):
        workflow = (Path(__file__).resolve().parents[2] / ".github/workflows/build-and-release.yml").read_text()
        windows = workflow.split("  build_windows:\n", 1)[1].split("\n  publish:", 1)[0]
        self.assertLess(windows.index("git config --global core.autocrlf false"), windows.index("uses: actions/checkout@"))
