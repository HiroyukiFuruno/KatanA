"""Guard the test job's cache-space mitigation without parsing all YAML."""

from pathlib import Path
import re
import unittest

from ci_build_contract import CiBuildContract, current_test_job, step_block


class CiResourceContractTest(CiBuildContract, unittest.TestCase):
    def test_local_gates_keep_ci_symbol_only_profile_defaults(self):
        justfile = (Path(__file__).resolve().parents[2] / "Justfile").read_text(
            encoding="utf-8"
        )
        for name, value in (
            ("CARGO_PROFILE_DEV_DEBUG", "0"),
            ("CARGO_PROFILE_TEST_DEBUG", "0"),
            ("CARGO_PROFILE_DEV_STRIP", "none"),
            ("CARGO_PROFILE_TEST_STRIP", "none"),
        ):
            self.assertIn(
                f'export {name} := env_var_or_default("{name}", "{value}")',
                justfile,
            )
            for platform in ("linux", "windows"):
                compose_path = (
                    Path(__file__).resolve().parents[2]
                    / f"platforms/{platform}/ci/compose.yml"
                )
                compose = compose_path.read_text(encoding="utf-8")
                self.assertIn(f"      - {name}\n", compose)
        self.assertNotRegex(
            justfile,
            r"export CARGO_PROFILE_(DEV|TEST)_(OPT_LEVEL|DEBUG_ASSERTIONS|OVERFLOW_CHECKS)",
        )

    def test_separate_screenshot_workspace_runs_before_acceptance(self):
        job = current_test_job()
        name = "Test screenshot harness contracts"
        contracts = step_block(job, name)
        self.assertIn("shell: bash", contracts)
        self.assertIn("CARGO_TARGET_DIR: target/screenshot-harness", contracts)
        self.assertIn(
            "cargo test --locked --release --manifest-path scripts/screenshot/Cargo.toml",
            contracts,
        )
        acceptance = step_block(job, "Run multi-format headless acceptance")
        condition = "if: github.event_name == 'pull_request'"
        self.assertIn(condition, contracts)
        self.assertIn(condition, acceptance)
        self.assertNotIn("github.head_ref", contracts)
        self.assertNotIn("github.head_ref", acceptance)
        self.assertIn("if: always() && (github.event_name == 'pull_request'",
                      step_block(job, "Upload multi-format headless evidence"))
        self.assertLess(job.index(name), job.index("- name: Run multi-format headless acceptance"))

    def test_cache_measurement_is_opt_in_and_does_not_replace_ci(self):
        root = Path(__file__).resolve().parents[2]
        normal = (root / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        workflow = (root / ".github/workflows/windows-cache-measurement.yml").read_text(encoding="utf-8")
        self.assertNotIn("windows-cache-cold:", normal)
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("pull_request:", workflow)
        self.assertIn("types: [ready_for_review, synchronize, labeled, reopened]", workflow)
        for name in ("windows-cache-cold", "windows-cache-warm", "windows-cache-comparison"):
            job = re.search(rf"(?ms)^  {name}:\n(.*?)(?=^  [A-Za-z][\w-]*:\n|\Z)", workflow).group(1)
            self.assertIn("github.event_name == 'workflow_dispatch'", job)
            self.assertIn("github.event_name == 'pull_request'", job)
            self.assertIn("contains(github.event.pull_request.labels.*.name, 'measure-windows-cache')", job)
        self.assertIn("test ! -e target/debug && test ! -e target/.rustc_info.json", workflow)
        self.assertIn("--diagnostic-payload", workflow)
        self.assertIn("fail-on-cache-miss: true", workflow)
        self.assertIn("scripts/ci/compare_windows_cache_measurements.py", workflow)
        self.assertIn("test_compare_windows_cache_measurements.py", normal)
        self.assertIn("cargo test --workspace", current_test_job())

    def test_release_cache_measurement_reuses_windows_entry_without_publishing(self):
        root = Path(__file__).resolve().parents[2]
        workflow = (root / ".github/workflows/windows-cache-measurement.yml").read_text(encoding="utf-8")
        self.assertIn("release_build:", workflow)
        self.assertIn("type: boolean", workflow)
        self.assertIn('profile="release"', workflow)
        self.assertIn('selection="release-build"', workflow)
        self.assertIn("cargo build --workspace --release", workflow)
        self.assertIn("./.github/actions/setup-windows-skia", workflow)
        for name in ("RUST_TEST_THREADS", "CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG",
                     "CARGO_PROFILE_DEV_STRIP", "CARGO_PROFILE_TEST_STRIP"):
            self.assertIn(f"-u {name}", workflow)
        for path in ("~/.cargo/registry/index", "~/.cargo/registry/cache", "~/.cargo/git/db", "target"):
            self.assertIn(path, workflow)
        self.assertIn("measure-release-${GITHUB_RUN_ID}-${GITHUB_RUN_ATTEMPT}", workflow)
        self.assertIn("cache-save.json", workflow)
        self.assertIn("cache-restore.json", workflow)
        self.assertIn("archive_size_bytes", workflow)
        self.assertIn("cache transfer evidence is incomplete", workflow)
        self.assertNotIn("Publish Release", workflow)
        self.assertIn("contains(github.event.pull_request.labels.*.name, 'measure-windows-cache')", workflow)
        self.assertIn("cargo test --workspace", workflow)

    def test_manual_master_ci_runs_all_release_checks(self):
        workflow = (Path(__file__).resolve().parents[2] / ".github/workflows/test-and-build.yml").read_text(
            encoding="utf-8"
        )
        manual = "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master'"
        for name in ("test", "lint", "supply-chain", "codeql"):
            job = re.search(rf"(?ms)^  {name}:\n(.*?)(?=^  [A-Za-z][\w-]*:\n|\Z)", workflow).group(1)
            self.assertIn(manual, job)
            self.assertIn("github.event_name == 'push'", job)
        job = current_test_job()
        for name in ("Test screenshot harness contracts", "Run multi-format headless acceptance",
                     "Install coverage tool", "Run coverage"):
            self.assertIn(manual, step_block(job, name))
            self.assertIn("github.event_name == 'push'", step_block(job, name))

    def test_cold_font_diagnostic_keeps_full_suite_and_isolates_debug(self):
        job = current_test_job()
        diagnostic_name = "Measure cold real-font lookup (Windows)"
        diagnostic = step_block(job, diagnostic_name)
        self.assertIn("if: runner.os == 'Windows'", diagnostic)
        self.assertIn("DEBUG: 'true'", diagnostic)
        self.assertIn("cargo test --locked -p katana-ui --lib", diagnostic)
        self.assertIn("-- --exact --nocapture", diagnostic)
        self.assertIn(
            "preview_pane::document_surface::font_lookup::tests::"
            "real_background_worker_returns_result_with_identity_while_ui_paints",
            diagnostic,
        )
        self.assertLess(job.index(diagnostic_name), job.index("- name: Run tests"))
        self.assertNotIn("DEBUG", step_block(job, "Run tests"))
        source = Path(__file__).resolve().parents[2] / (
            "crates/katana-ui/src/preview_pane/document_surface/font_lookup_tests.rs"
        )
        self.assertIn(
            "fn real_background_worker_returns_result_with_identity_while_ui_paints()",
            source.read_text(encoding="utf-8"),
        )

    def test_space_mitigation_and_cache_namespace(self):
        job = current_test_job()
        self.assertIn("os: [macos-latest, windows-latest, ubuntu-latest]", job)

        for name, value in (
            ("CARGO_PROFILE_DEV_DEBUG", "0"),
            ("CARGO_PROFILE_TEST_DEBUG", "0"),
            ("CARGO_PROFILE_DEV_STRIP", "none"),
            ("CARGO_PROFILE_TEST_STRIP", "none"),
        ):
            self.assertRegex(job, rf"(?m)^      {name}: {value}$")

        cache = step_block(job, "Cache Cargo registry & target")
        self.assertRegex(cache, r"(?m)^          key: \$\{\{ runner.os \}\}-cargo-test-no-debug-info-v1-\$\{\{ hashFiles\('\*\*/Cargo.lock'\) \}\}$")
        self.assertRegex(cache, r"(?m)^          restore-keys: \|\n            \$\{\{ runner.os \}\}-cargo-test-no-debug-info-v1-\n\s*\Z")
        self.assertNotRegex(job, r"CARGO_PROFILE_(DEV|TEST)_(OPT_LEVEL|DEBUG_ASSERTIONS|OVERFLOW_CHECKS)")

    def test_existing_test_and_acceptance_commands_remain(self):
        job = current_test_job()
        sweep_install = step_block(job, "Install cargo-sweep")
        self.assertIn("cargo install cargo-sweep --version 0.8.0 --locked", sweep_install)
        self.assertIn("cargo sweep --version", sweep_install)
        sweep_contract = step_block(job, "Verify Cargo sweep safety contract")
        self.assertIn("test_cargo_*guard.py", sweep_contract)
        check_types = step_block(job, "Check types")
        self.assertIn("run: cargo check --workspace", check_types)
        tests = step_block(job, "Run tests")
        self.assertIn("bash scripts/ci/with-office-test-worker.sh 'cargo test --workspace'", tests)

        acceptance = step_block(job, "Run multi-format headless acceptance")
        self.assertIn("scripts/screenshot/run.sh", acceptance)
        self.assertIn("v0-22-38-multi-format-documents.json", acceptance)
        upload = step_block(job, "Upload multi-format headless evidence")
        self.assertIn("multi-format-headless-${{ runner.os }}", upload)

        coverage = step_block(job, "Run coverage")
        self.assertIn("runner.os == 'macOS'", coverage)
        self.assertIn("JOBS=1 just coverage", coverage)


def load_tests(loader, tests, pattern):
    import docker_cache_contract

    tests.addTests(loader.loadTestsFromModule(docker_cache_contract))
    return tests


if __name__ == "__main__":
    unittest.main()
