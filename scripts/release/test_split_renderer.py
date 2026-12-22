"""KRR の分離後も V8 の実装と所有元が一意であることを確認する。"""
import importlib.util
from pathlib import Path
import tempfile
import unittest

path = Path(__file__).with_name("test-render-dependency-contract.py")
spec = importlib.util.spec_from_file_location("renderer_fixtures", path)
fixtures = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixtures)


class SplitRenderer(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.base = Path(scratch.name)
        self.graph = fixtures.valid_metadata()
        packages = self.graph["packages"]
        packages[0]["dependencies"][0]["req"] = "=0.4.27"
        packages[3] = fixtures.package("katana-render-runtime", "0.4.27")
        self.engine = fixtures.package("katana-js-runtime", "0.1.2")
        self.engine["manifest_path"] = str(self.base / "Cargo.toml")
        packages[4] = self.engine
        self.edges = [{"id": packages[3]["id"], "dependencies": ["diagram"]},
                      {"id": "diagram", "dependencies": [self.engine["id"]]}]
        self.graph["resolve"] = {"nodes": self.edges}
        self.vendor = self.base / "vendor/private-v8"
        (self.vendor / "src").mkdir(parents=True)
        (self.vendor / "src/mod.rs").touch()
        (self.vendor / "build.rs").touch()

    def test_real_owner_required(self):
        self.assertEqual([], fixtures.MODULE.validate(self.graph))
        (self.vendor / "build.rs").unlink()
        self.assertIn("renderer private V8 source is missing", fixtures.MODULE.validate(self.graph))

    def test_rejects_unrelated_runtime(self):
        self.edges[1]["dependencies"].clear()
        self.assertTrue(fixtures.MODULE.validate(self.graph))

    def test_rejects_multiple_runtimes_or_external_v8(self):
        for name in ("katana-js-runtime", "v8"):
            self.graph["packages"].append(fixtures.package(name, "1.0.0"))
            self.assertTrue(fixtures.MODULE.validate(self.graph))
            self.graph["packages"].pop()

    def test_rejects_path_runtime(self):
        self.engine["source"] = None
        self.assertTrue(fixtures.MODULE.validate(self.graph))


if __name__ == "__main__":
    unittest.main()
