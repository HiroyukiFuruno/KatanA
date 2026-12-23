# ============================================================
# Tests / Checks
# ============================================================

# Run AST-based custom linters (comment style, etc.)
ast-lint:
    {{CARGO}} test -j {{JOBS}} -p katana-linter ast_linter -- --nocapture

# cargo check (type check only, fast)
type-check:
    {{CARGO}} check --workspace

# Run impacted unit tests (local default)
test: test-docker-volume-lifecycle test-cargo-sweep-contract test-ci-resource-contract test-html-host-contract test-commonmark-html-trace test-commonmark-backend test-custom-cursor-cache test-wgpu-native-surface-size test-impacted

# WHY: screenshot専用workspaceの変更を全workspace検査から分離し、macOS strict検査を条件付きで実行する。
test-screenshot-impacted:
    {{RTK_CMD}}scripts/runner/impacted.py screenshot-test

# vendor workspaceの別lockを更新せず、Cargo成果物とは独立したcacheで実要約moduleを直接検査する。
test-commonmark-html-trace:
    {{RTK_CMD}}python3 -B scripts/ci/cargo_target_init.py tmp/contract-test-cache --run bash -euc '{{RTK_CMD}}rustc --edition 2024 -D warnings --test vendor/egui_commonmark_upstream/egui_commonmark/src/parsers/pulldown/html_trace_summary.rs -o tmp/contract-test-cache/commonmark-html-trace.exe && {{RTK_CMD}}tmp/contract-test-cache/commonmark-html-trace.exe'

# root lockとUIのfeature集合で、workspace外の既存patched backendを検査する。
test-commonmark-backend:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --locked -j {{JOBS}} -p katana-ui -p egui_commonmark_backend --lib lazy_highlighting_tests

# workspace外のcursor修正も、UIと同じfeature集合で通常検査へ含める。
test-custom-cursor-cache:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --locked -j {{JOBS}} -p katana-ui -p egui-winit --lib cursor_cache::tests

# 実描画に使う寸法判定moduleを、追加のGPU環境なしで全OSの通常検査へ含める。
test-wgpu-native-surface-size:
    {{RTK_CMD}}python3 -B scripts/ci/cargo_target_init.py tmp/contract-test-cache --run bash -euc '{{RTK_CMD}}rustc --edition 2024 -D warnings --test vendor/egui-wgpu/src/native_surface_size.rs -o tmp/contract-test-cache/wgpu-native-surface-size.exe && {{RTK_CMD}}tmp/contract-test-cache/wgpu-native-surface-size.exe'

# デバッグ情報の容量対策で全test・coverage・受入を削減していないことを確認する。
test-ci-resource-contract:
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/ci -p test_isolated_test_config.py -v
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/ci -p test_with_scratch.py -v
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/ci -p test_ci_resource_contract.py -v
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/ci -p test_native_profiler_job_contract.py -v
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/runner -p test_impacted.py -v

# 実Cargoのロック競合と不明なtarget構造で、cache整理が安全に停止することを確認する。
test-cargo-sweep-contract:
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/ci -p 'test_cargo_*guard.py' -v

# 原本・viewport・fragmentの誤一致を、描画実行前に検出する。
test-html-host-contract:
    {{RTK_CMD}}python3 scripts/ci/test_html_fixture_host_contract.py
    {{RTK_CMD}}python3 scripts/ci/test_html_host_process_group.py

# Run tests for katana-core only
test-core:
    {{CARGO}} test -p katana-core

# Run tests for katana-ui only
test-ui:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test -p katana-ui

# Run the supplied Office and HTML fixtures through the explicit acceptance gate.
test-document-fixtures: test-html-host-contract
    scripts/ci/document-fixture-acceptance.sh

# WHY: テーマ設定値だけではPDFの実色を保証できないため、明示Popplerで実出力を検査する。
test-pdf-theme:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --locked -j {{JOBS}} -p katana-ui --lib --features external-fixture-acceptance shell_ui::pdf_theme_tests -- --test-threads=1 --nocapture

# Execute paint-metrics coordinate extraction independently from Office/V8 integration checks.
test-paint-metrics:
    {{CARGO}} test --locked --manifest-path scripts/paint-metrics/Cargo.toml

# Run tests with verbose output
test-verbose:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --workspace -- --nocapture

# Run a specific test (e.g., just T=test_name test-specific)
test-specific:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --workspace -- {{T}}

# WHY: 採取環境の成否を製品の必須検査に混ぜず、同じ実採取回帰を明示実行する。
test-native-html-diagnostics:
    @if [ "$(uname -s)" != "Darwin" ]; then printf '%s\n' 'Native HTML sampling requires macOS'; exit 1; fi
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env {{CARGO}} test --locked -p katana-ui --lib --features native-profiler-diagnostics app::action::html_navigation::diagnostics::tests::sample_captures_owned_child_pid_to_workspace_failure_directory -- --exact --nocapture

# Run integration tests - fixture tests only (requires: egui_kittest)
test-integration: check-native-office-worker-contract
    {{RTK_CMD}}bash scripts/ci/with-office-test-worker.sh "{{CARGO}} test --locked -j {{JOBS}} -q --workspace --test ui_integration_fixture -- --test-threads={{JOBS}} fixture"

# WHY: Linux workspace test は current_exe の推測ではなく実 Office worker を使う必要がある。
check-linux-office-worker-contract:
    {{RTK_CMD}}bash scripts/ci/check-linux-office-worker-contract.sh

# WHY: Native test entrypoint は実 Office worker の絶対パスを明示する必要がある。
check-native-office-worker-contract:
    {{RTK_CMD}}bash scripts/ci/check-native-office-worker-contract.sh

# Verify the managed Docker volume lifecycle with disposable labeled fixtures.
test-docker-volume-lifecycle:
    {{RTK_CMD}}python3 -B scripts/docker/test-volume-lifecycle.py -v

# Docker依存キャッシュの分離・trusted opt-in・回帰契約を検査する。
test-docker-cache-contract:
    {{RTK_CMD}}python3 -B scripts/ci/docker_cache_contract.py -v

# アプリと同じ HTTP クライアントで日本語の解説本文を確認する。
test-linter-docs-live:
    KATANA_TEST_LIVE_RULE_DOCS=1 {{CARGO}} test --locked -j {{JOBS}} -p katana-ui --lib linter_docs::tests -- --nocapture

# 未取得の画像と文書の絶対パスを KATANA_TEST_PREVIEW_PNG と KATANA_TEST_PREVIEW_OFFICE に指定する。
test-icloud-preview: check-native-office-worker-contract
    {{RTK_CMD}}bash scripts/ci/with-office-test-worker.sh "python3 -B scripts/ci/check_icloud_preview.py"

# 通常の push と同じ環境で実ワーカーを一度だけ準備し、表示・終了・再表示をまとめて検査する。
test-office-reopen: check-native-office-worker-contract
    {{RTK_CMD}}bash scripts/ci/with-office-test-worker.sh "{{CARGO}} test --locked -j {{JOBS}} -p katana-ui --lib -- office_cache_tests office_cancel_tests doc_close_latency_tests --nocapture --test-threads=1"

# Use real Docker containers, including stopped-volume references, without project images.
check-docker-volume-lifecycle:
    {{RTK_CMD}}python3 -B scripts/docker/test-volume-lifecycle-real.py -v

# Verify test execution in isolated Linux environment
check-linux: check-linux-office-worker-contract check-docker-volume-lifecycle
    {{RTK_CMD}}python3 -B scripts/ci/docker_cache.py linux -- -e RUST_TEST_THREADS="{{RUST_TEST_THREADS}}" -e RUSTFLAGS="{{RUSTFLAGS}} -C link-arg=-fuse-ld=lld" ubuntu-test bash -c "ulimit -c 0 && cargo sweep --time 7 --dry-run && python3 scripts/ci/test_html_fixture_host_contract.py && python3 scripts/ci/test_html_host_process_group.py && bash scripts/ci/with-office-test-worker.sh 'cargo test --locked -q --workspace'"

# Skia の公開バイナリに合わせて、Linux からの型検査だけ動的 CRT を使用する。
# 配布用の静的 CRT での全テストの型検査と実行は Windows CI が担当する。
check-windows:
    {{RTK_CMD}}python3 -B scripts/ci/docker_cache.py windows -- windows-test bash -c "cargo sweep --time 7 --dry-run && CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=-crt-static cargo xwin check --locked -q --workspace --target x86_64-pc-windows-msvc --tests"

# Verify test/compilation across all target platforms (Linux, Windows)
check-platforms: check-linux check-windows

# Run tests and verify 100% test coverage (requires cargo-llvm-cov)
coverage:
    JOBS={{JOBS}} {{RTK_CMD}}scripts/ci/coverage.sh

# WHY: 同等性を測る候補を既存の必須検査から分離し、未証明の省略を防ぐ。
nextest-shadow:
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- env CARGO={{quote(CARGO)}} python3 -B scripts/release/run-nextest-shadow.py

# WHY: 比較候補の安全契約だけを、製品の重い再ビルド無しで検証する。
test-nextest-shadow-contract:
    {{RTK_CMD}}python3 -B -m unittest discover -s scripts/release -p 'test_nextest_shadow*.py' -v

# Quick verification (skip slow fixture tests; ast-lint runs inside cargo test)
check-light: sweep fmt-check biome-js-lint lint-impacted
    {{RTK_CMD}}python3 -B scripts/ci/isolated-test-config.py -- {{RTK_CMD}}scripts/runner/impacted.py test -- --skip fixture
    @echo "✅ Light checks passed"

# Fast impacted verification (local default)
check: sweep fmt-check biome-js-lint lint-impacted test check-platforms

# WHY: push 前はホスト上の検査を実行し、他OSはCIで検証する。
check-push: sweep fmt-check biome-js-lint lint-impacted test test-screenshot-impacted
    @echo "✅ All checks passed"

# Apple Silicon で Draft の対象を検査し、要約を PR に提出する
mac-evidence pr:
    {{RTK_CMD}}python3 -B scripts/ci/mac_evidence/collect.py "{{pr}}" --publish

# Full local verification incl. cross-platform checks
check-local: sweep fmt lint test-integration coverage check-platforms
    @echo "✅ All checks passed"

# Pre-push hook equivalent checks
pre-push: check
