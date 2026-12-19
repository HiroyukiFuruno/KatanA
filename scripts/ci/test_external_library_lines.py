"""同梱コードの承認範囲と200行の境界を確認する。"""
from pathlib import Path
import json
import sys
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
from check_file_length import LIMIT, approved_library


class ExternalLibraryLines(unittest.TestCase):
    def test_only_existing_unmodified_sources_are_approved(self):
        registry = SCRIPTS / "ci/external-library-lines.json"
        records = json.loads(registry.read_text(encoding="utf-8"))["sha256"]
        self.assertTrue(records)
        for name in records:
            with self.subTest(path=name):
                self.assertTrue(name.startswith("vendor/"))
                source = (SCRIPTS.parent / name).read_bytes()
                self.assertGreater(len(source.splitlines()), LIMIT)
                self.assertTrue(approved_library(name, source))
                self.assertFalse(approved_library(name, source + b"\n"))
                self.assertFalse(approved_library("vendor/katana.rs", source))
                self.assertFalse(approved_library("crates/katana-ui/src/lib.rs", source))


if __name__ == "__main__":
    unittest.main()
