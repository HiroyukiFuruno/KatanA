"""固定したmacOS CI相当のローカル検査ステップを返す。"""

from __future__ import annotations


def steps() -> list[tuple[str, list[str]]]:
    """CIの順序を保った、rtk投入前のargvを返す。"""
    return [
        ("type-check", ["cargo", "check", "--workspace"]),
        ("resource-contract", ["python3", "-B", "scripts/release/test-draft-ci-contract.py", "-v"]),
        ("resource-ci", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_ci_resource_contract.py", "-v"]),
        ("resource-profiler", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_native_profiler_job_contract.py", "-v"]),
        ("resource-observe", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_observe_ci_command.py", "-v"]),
        ("resource-windows-observe", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_windows_ci_observation_contract.py", "-v"]),
        ("resource-windows-measure", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_compare_windows_cache_measurements.py", "-v"]),
        ("resource-windows-cache", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_windows_compiled_cache_contract.py", "-v"]),
        ("resource-windows-shell", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_windows_shell_entry_contract.py", "-v"]),
        ("resource-cache-observe", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_observe_compiled_cache.py", "-v"]),
        ("resource-windows-target", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/release", "-p", "test_windows_target_cache_identity.py", "-v"]),
        ("resource-impacted", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/runner", "-p", "test_impacted.py", "-v"]),
        ("cargo-sweep-version", ["cargo", "sweep", "--version"]),
        ("cargo-guard", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_cargo_*guard.py", "-v"]),
        ("isolated-config", ["python3", "-B", "-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_isolated_test_config.py", "-v"]),
        ("commonmark-cache", ["python3", "-B", "scripts/ci/isolated-test-config.py", "--", "cargo", "test", "--locked", "-p", "katana-ui", "-p", "egui_commonmark_backend", "--lib", "lazy_highlighting_tests"]),
        ("commonmark-trace", ["just", "test-commonmark-html-trace"]),
        ("cursor-cache", ["python3", "-B", "scripts/ci/isolated-test-config.py", "--", "cargo", "test", "--locked", "-p", "katana-ui", "-p", "egui-winit", "--lib", "cursor_cache::tests"]),
        ("surface-size", ["just", "test-wgpu-native-surface-size"]),
        ("workspace", ["env", "KATANA_HTML_FAILURE_SAMPLE=1", "KATANA_TEST_INVENTORY_OUTPUT=target/test-inventory/local/normal.json", "bash", "scripts/ci/with-office-test-worker.sh", "cargo test --workspace"]),
        ("lint", ["just", "lint"]),
        ("native-html", ["just", "test-native-html-diagnostics"]),
        ("harness", ["env", "CARGO_TARGET_DIR=target/screenshot-harness", "python3", "-B", "scripts/ci/isolated-test-config.py", "--", "cargo", "test", "--locked", "--release", "--manifest-path", "scripts/screenshot/Cargo.toml"]),
        ("acceptance", ["scripts/screenshot/run.sh", "--request", "scripts/screenshot/examples/v0-22-38-multi-format-documents.json", "--output", "target/multi-format-headless-macOS"]),
        ("coverage", ["env", "KATANA_TEST_INVENTORY_DIRECTORY=target/test-inventory/local/coverage", "RUSTUP_TOOLCHAIN=1.99.1", "JOBS=1", "just", "coverage"]),
        ("inventory", ["python3", "-B", "scripts/release/compare-test-invocations.py", "--directory", "target/test-inventory/local"]),
    ]
