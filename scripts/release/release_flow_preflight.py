from __future__ import annotations

from release_flow_fixtures import ROOT, run_blocks


class PreflightCases:
    def test_native_dependency_contract_is_built_once_before_release_unit_tests(self) -> None:
        preflight = (ROOT / "scripts/release/preflight.sh").read_text(encoding="utf-8")
        build = "cargo build --locked --offline --quiet -p katana-linter --bin dependency-contract"
        unit_tests = "python3 -m unittest discover -s scripts/release -p 'test_*.py'"
        self.assertEqual(preflight.count(build), 1)
        self.assertLess(preflight.index(build), preflight.index(unit_tests))

    def test_preflight_runs_hyphenated_postpublication_binding_suites(self) -> None:
        preflight = (ROOT / "scripts/release/preflight.sh").read_text(encoding="utf-8")
        for command in (
            "python3 -B scripts/release/test-postpublication-source-binding.py",
            "python3 -B scripts/release/test-postpublication-run-admission.py",
        ):
            with self.subTest(command=command):
                self.assertEqual(preflight.count(command), 1)

    def test_supply_chain_covers_host_and_tool_locked_graphs_at_all_entrypoints(self) -> None:
        entry = "bash scripts/ci/check-supply-chain.sh"
        checker = ROOT / "scripts/ci/check-supply-chain.sh"
        self.assertTrue(checker.is_file(), "Host and tool locks need one shared supply-chain gate")
        source = checker.read_text(encoding="utf-8")
        self.assertIn("set -euo pipefail", source)
        self.assertIn('cargo-deny --locked --manifest-path "$manifest" --config deny.toml check --hide-inclusion-graph', source)
        for manifest in ("Cargo.toml", "scripts/screenshot/Cargo.toml", "scripts/paint-metrics/Cargo.toml"):
            self.assertIn(manifest, source)
        for path in (
            "just/quality.just", "scripts/release/preflight.sh",
            ".github/workflows/test-and-build.yml",
        ):
            with self.subTest(path=path):
                self.assertIn(entry, (ROOT / path).read_text(encoding="utf-8"))
        recipe = (ROOT / "just/quality.just").read_text(encoding="utf-8")
        self.assertNotIn("{{RTK_CMD}}" + entry, recipe)

    def test_coverage_installer_is_pinned_before_execution(self) -> None:
        workflow = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        self.assertNotIn("/releases/latest/download/cargo-llvm-cov", workflow)
        self.assertLess(workflow.index("- name: Install coverage tool\n"), workflow.index("- name: Run coverage\n"))
        install = workflow.split("- name: Install coverage tool\n", 1)[1].split("\n      - ", 1)[0]
        self.assertRegex(
            install,
            r"(?m)^        uses:[ \t]+taiki-e/install-action@[0-9a-f]{40}(?:[ \t]+#.*)?[ \t]*$",
        )
        self.assertIn("tool: cargo-llvm-cov@0.9.1", install)
        self.assertIn("fallback: none", install)
        condition = ("if: runner.os == 'macOS' && (github.event_name == 'pull_request' || github.event_name == 'push' || "
                     "(github.event_name == 'workflow_dispatch' "
                     "&& github.ref == 'refs/heads/master'))")
        self.assertIn(condition, install)
        coverage_step = workflow.split("- name: Run coverage\n", 1)[1].split("\n      - name:", 1)[0]
        self.assertIn(condition, coverage_step)
        coverage = next(block for block in run_blocks(workflow) if "JOBS=1 just coverage" in block)
        self.assertNotIn("curl", coverage)
        self.assertIn("rustup component add llvm-tools-preview", coverage)
