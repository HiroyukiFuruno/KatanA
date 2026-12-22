"""保護ブランチで使う版更新を、実際の Git の親とツリーで検査する。"""
import subprocess
import tempfile
from pathlib import Path
import unittest

from manual_bump_graphql import build_request
from manual_bump_transition import verify_reviewed_bump
from reviewed_version_files import reviewed_files, SCREEN


class ReviewedFiles(unittest.TestCase):
    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, check=True, text=True, capture_output=True).stdout.strip()

    def save(self, path, data):
        p = self.root / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(data)

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.save("Cargo.toml", '[workspace]\nmembers = ["app"]\n[workspace.package]\nversion = "0.1.0"\n')
        self.save("app/Cargo.toml", '[package]\nname = "app"\nversion.workspace = true\n')
        self.save("crates/katana-ui/Info.plist", '<key>CFBundleShortVersionString</key><string>v0.1.0</string>\n')
        lock = 'version = 4\n\n[[package]]\nname = "app"\nversion = "0.1.0"\n'
        self.save("Cargo.lock", lock)
        self.save(SCREEN, lock + '\n[[package]]\nname = "tool"\nversion = "0.1.0"\n')
        for lang, path in (("en", "CHANGELOG.md"), ("ja", "CHANGELOG.ja.md")):
            self.save(path, "# Changes\n\n## [0.1.0] - before\n")
            self.save(f"scripts/release/notes/v0.1.1.{lang}.md", "### Changes\n\n- Reviewed " + lang + "\n")
        self.git("add", ".")
        self.base = self.git("commit-tree", self.git("write-tree"), "-m", "trigger")
        self.version = "v0.1.1"
        self.expected = reviewed_files(self.root, self.base, self.version)
        for path, data in self.expected.items():
            self.save(path, data)

    def merge(self):
        self.git("add", ".")
        tree = self.git("write-tree")
        generated = self.git("commit-tree", tree, "-p", self.base, "-m", "generated")
        merged = self.git("commit-tree", tree, "-p", self.base, "-p", generated, "-m", "reviewed")
        return verify_reviewed_bump(self.root, self.base, merged, self.version)

    def test_exact_version_and_reviewed_notes(self):
        self.assertEqual(len(self.expected), 6)
        self.assertIn('name = "tool"\nversion = "0.1.0"', self.expected[SCREEN])
        self.assertIn('name = "app"\nversion = "0.1.1"', self.expected[SCREEN])
        self.assertIn("(JST)\n\n### Changes\n\n- Reviewed ja", self.expected["CHANGELOG.ja.md"])
        request = build_request(self.root, self.base, self.version)
        self.assertEqual(len(request["variables"]["input"]["fileChanges"]["additions"]), 6)
        self.assertEqual(len(self.merge()), 2)

    def test_unrelated_edits_in_each_generated_file_rejected(self):
        for name in [SCREEN, "CHANGELOG.md", "CHANGELOG.ja.md"]:
            data = self.expected[name]
            self.save(name, data + "altered\n")
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.merge()
            self.save(name, data)
        self.save("app/extra", "unreviewed")
        with self.assertRaises(ValueError):
            self.merge()


if __name__ == "__main__":
    unittest.main()
