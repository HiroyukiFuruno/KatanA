#!/usr/bin/env bash
# =============================================================================
# KatanA — Linuxbrew Formula Contract Verifier
# =============================================================================
# Purpose:
#   Linuxbrew の Formula が、ユーザー向けコマンド名 `katana-desktop` を
#   継続してインストールすることを検証する。
#
#   リリース成果物内の実行ファイル名は `KatanA` だが、Homebrew 経由の
#   公開コマンド名は `katana-desktop` で固定する。
# =============================================================================

set -euo pipefail

UPDATER_PATH="scripts/release/update-linuxbrew.sh"
EXPECTED_INSTALL='bin.install \"KatanA\" => \"katana-desktop\"'
EXPECTED_OFFICE_WORKER_INSTALL='bin.install \"kdv-office-worker\"'
EXPECTED_LINK_OVERWRITE='link_overwrite \"bin/katana-desktop\"'

fail() {
    echo "::error::LINUXBREW FORMULA CONTRACT VIOLATION: $*" >&2
    echo "FAIL: $*" >&2
    exit 1
}

ok() { echo "OK: $*"; }

[[ -f "$UPDATER_PATH" ]] || fail "Linuxbrew updater not found at: $UPDATER_PATH"

if ! grep -qF "$EXPECTED_INSTALL" "$UPDATER_PATH"; then
    fail "Linuxbrew formula must install 'KatanA' as the public 'katana-desktop' command"
fi

if ! grep -qF "$EXPECTED_OFFICE_WORKER_INSTALL" "$UPDATER_PATH"; then
    fail "Linuxbrew formula must install 'kdv-office-worker' next to 'katana-desktop'"
fi

if ! grep -qF "$EXPECTED_LINK_OVERWRITE" "$UPDATER_PATH"; then
    fail "Linuxbrew formula must overwrite stale 'katana-desktop' links from older versions"
fi

check_rendered_formula() {
    local mode="$1" class="$2" formula
    formula=$(env -u GITHUB_TOKEN -u HOMEBREW_KATANA_GIT_TOKEN bash "$UPDATER_PATH" v0.22.50 "$(printf '%064d' 0)" KatanA-linux-x86_64.tar.gz "$mode")
    grep -Fxq "class $class < Formula" <<< "$formula" || fail "unexpected Formula class: $class"
    grep -Fxq '  desc "Markdown viewer with live preview and Mermaid diagrams"' <<< "$formula" || fail "description"
    grep -A1 '^  url ' <<< "$formula" | grep -Fxq '  version "0.22.50"' || fail "URL must precede version"
    grep -Fxq '  test do' <<< "$formula" || fail "missing test"
    grep -Fxq '    assert_path_exists bin/"katana-desktop"' <<< "$formula" || fail "missing CLI"
    grep -Fxq '    output = shell_output("#{bin}/kdv-office-worker 2>&1", 64)' <<< "$formula" || fail "exit code"
    grep -Fxq '    assert_match "KDV office worker usage error: workspace argument is missing", output' <<< "$formula" || fail "usage"
}

check_rendered_formula --print-versioned KatanaDesktopAT02250
check_rendered_formula --print-latest KatanaDesktop

ok "Linuxbrew formula command contract satisfied ($UPDATER_PATH)"
