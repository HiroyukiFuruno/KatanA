"""保守用のCI変更と本体修正の境界をGitの履歴で検証する。"""

import unittest

import test_maintenance_scope as fixture

BRANCH = "release/ci-maintenance-test"


class CiMaintenanceHistory(unittest.TestCase):
    def setUp(self):
        self.case = fixture.MaintenanceScopeTests()
        self.addCleanup(self.case.doCleanups)
        self.case.setUp()
        self.case.write(fixture.WORKFLOW, "on:\n  pull_request:\n    paths-ignore:\n      - 'scripts/**'\n")
        self.case.base = self.case.commit("base with release scope")
        self.case.write("scripts/release/check-pr-ready.sh",
                        (fixture.SOURCE / "check-pr-ready.sh").read_text() + "\n", executable=True)
        self.case.commit("ci change")
        self.case.write("crates/example/src/lib.rs", "pub fn updated() {}\n")
        self.case.head = self.case.commit("isolated Rust change")

    def test_verified_ci_and_rust_use_maintenance_preflight(self):
        self.case.run_workflow(BRANCH, "false")
        self.assertNotEqual(self.case.check(branch="fix/maintenance-test").returncode, 0)

    def test_mixed_commit_cannot_use_ci_scope(self):
        self.case.write("scripts/test.py", "print(1)\n")
        self.case.write("crates/example/src/lib.rs", "pub fn other() {}\n")
        self.case.head = self.case.commit("mixed")
        self.assertIn("separate Rust", self.case.check(branch=BRANCH).stderr)

    def test_release_inputs_and_archive_are_never_ci_maintenance(self):
        valid = self.case.head
        paths = ("Cargo.lock", "crates/example/Cargo.toml", "openspec/specs/test/spec.md",
                 fixture.WORKFLOW, "CHANGELOG.md")
        for number, path in enumerate(paths):
            with self.subTest(path=path):
                self.case.git("switch", "-qc", f"release/ci-test-{number}", valid)
                self.case.write(path, "forbidden\n")
                self.case.head = self.case.commit("forbidden input")
                self.assertNotEqual(self.case.check(branch=BRANCH).returncode, 0)


if __name__ == "__main__":
    unittest.main()
