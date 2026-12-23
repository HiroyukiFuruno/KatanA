#!/usr/bin/env bash
# =============================================================================
# KatanA — Release Asset Inspector
# =============================================================================
# Purpose:
#   リリース成果物の構造を実測で確認するための調査スクリプト。
#   リリース関連バグ(自動更新失敗、起動失敗、パッケージング異常等)を
#   調査する AI エージェント / 開発者は、コード読解より先に本スクリプトを
#   実行し、出力をトリアージ資料として添付すること。
#
# Usage:
#   ./scripts/dev/inspect-release-asset.sh <tag>            # 全アセット
#   ./scripts/dev/inspect-release-asset.sh <tag> linux      # 個別
#   ./scripts/dev/inspect-release-asset.sh <tag> windows
#   ./scripts/dev/inspect-release-asset.sh <tag> macos
#
# Examples:
#   ./scripts/dev/inspect-release-asset.sh v0.22.13
#   ./scripts/dev/inspect-release-asset.sh latest linux
#
# Output:
#   - 各アセットの SHA-256 / サイズ / 中身トップレベル構造
#   - checksums.txt との照合結果
#   - 期待ファイル名(`KatanA` / `KatanA.exe` / `KatanA Desktop.app`)の存在有無
# =============================================================================

set -euo pipefail

REPO="${KATANA_RELEASE_REPO:-HiroyukiFuruno/KatanA}"
TAG="${1:-}"
FILTER="${2:-all}"
SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ARCHITECTURE_VERIFIER="${SCRIPT_DIR}/../release/verify-binary-architecture.py"

if [[ -z "$TAG" ]]; then
    echo "Usage: $0 <tag> [linux|windows|macos|all]" >&2
    exit 1
fi

if ! command -v gh >/dev/null 2>&1 && ! command -v curl >/dev/null 2>&1; then
    echo "Error: gh または curl のいずれかが必要です。" >&2
    exit 1
fi

WORK_DIR="$(mktemp -d -t katana-release-inspect.XXXXXX)"
trap 'rm -rf "$WORK_DIR"' EXIT
cd "$WORK_DIR"

CYAN='\033[0;36m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
RED='\033[0;31m'
BOLD='\033[1m'
RESET='\033[0m'

info()    { printf "${CYAN}[INFO]${RESET}  %s\n" "$*"; }
ok()      { printf "${GREEN}[OK]${RESET}    %s\n" "$*"; }
warn()    { printf "${YELLOW}[WARN]${RESET}  %s\n" "$*"; }
fail()    { printf "${RED}[FAIL]${RESET}  %s\n" "$*"; }
section() { printf "\n${BOLD}== %s ==${RESET}\n" "$*"; }

source "${SCRIPT_DIR}/inspect-release-asset-helpers.sh"
# Per-asset inspection
# ---------------------------------------------------------------------------

inspect_tar_gz() {
    local name="$1"
    section "$name (tar.gz)"
    download "$name" || return
    echo "SHA-256: $(sha256_of "$name")"
    echo "--- top-level entries ---"
    tar -tzvf "$name" | awk '{ if (NF >= 6) print $0 }' | head -50
    echo
    if tar -tzf "$name" | grep -qxF "KatanA"; then
        ok "Asset contract OK: top-level 'KatanA' present"
    else
        fail "Asset contract VIOLATION: top-level 'KatanA' NOT found"
        echo "Actual top-level entries:"
        tar -tzf "$name" | awk -F/ '{print $1}' | sort -u
    fi
    if tar -tzf "$name" | grep -qxF "kdv-office-worker"; then
        ok "Asset contract OK: top-level 'kdv-office-worker' present"
    else
        fail "Asset contract VIOLATION: top-level 'kdv-office-worker' NOT found"
    fi
    inspect_architecture linux "$name"
}

inspect_zip() {
    local name="$1"
    local expected="$2"
    local expected_sidecar="$3"
    local entries
    section "$name (zip)"
    download "$name" || return
    echo "SHA-256: $(sha256_of "$name")"
    echo "--- entries (head 50) ---"
    entries=$(unzip -Z1 "$name")
    sed -n '1,50p' <<<"$entries"
    echo
    if grep -qxF "$expected" <<<"$entries"; then
        ok "Asset contract OK: '$expected' present"
    else
        fail "Asset contract VIOLATION: '$expected' NOT found"
        echo "Actual top-level entries:"
        awk -F/ '{print $1}' <<<"$entries" | sort -u | grep -v '^$' | sed -n '1,20p'
    fi
    if grep -qxF "$expected_sidecar" <<<"$entries"; then
        ok "Asset contract OK: '$expected_sidecar' present"
    else
        fail "Asset contract VIOLATION: '$expected_sidecar' NOT found"
    fi
    case "$name" in
        KatanA-windows*.zip) inspect_architecture windows "$name" ;;
        KatanA-macOS*.zip) inspect_architecture macos "$name" ;;
    esac
}

inspect_architecture() {
    local platform="$1"
    local name="$2"
    if python3 "$ARCHITECTURE_VERIFIER" "$platform" "$name"; then
        ok "Binary architecture contract satisfied"
    else
        fail "Binary architecture contract VIOLATION"
    fi
}

inspect_msi() {
    local name="$1"
    section "$name (msi)"
    download "$name" || return
    echo "SHA-256: $(sha256_of "$name")"
    info "MSI inspection requires lessmsi/msitools (skipped in lightweight inspector). Size: $(du -h "$name" | awk '{print $1}')"
}

# ---------------------------------------------------------------------------
# Checksums verification
# ---------------------------------------------------------------------------

verify_checksums() {
    section "checksums.txt verification"
    if ! download "checksums.txt"; then
        warn "checksums.txt not published for this tag"
        return
    fi
    cat checksums.txt
    echo "--- recomputed ---"
    for f in *; do
        [[ "$f" == "checksums.txt" ]] && continue
        [[ -f "$f" ]] || continue
        local h
        h="$(sha256_of "$f")"
        if grep -qF "$h" checksums.txt; then
            ok "$f matches published checksum"
        else
            fail "$f checksum mismatch (recomputed: $h)"
        fi
    done
}

# ---------------------------------------------------------------------------
# Dispatch
# ---------------------------------------------------------------------------

for asset in $(assets_for_filter); do
    case "$asset" in
        *.tar.gz) inspect_tar_gz "$asset" ;;
        KatanA-linux*.zip)   inspect_zip "$asset" "KatanA" "kdv-office-worker" ;;
        KatanA-windows*.zip) inspect_zip "$asset" "KatanA.exe" "kdv-office-worker.exe" ;;
        KatanA-macOS*.zip)   inspect_zip "$asset" "KatanA Desktop.app/" "KatanA Desktop.app/Contents/MacOS/kdv-office-worker" ;;
        *.msi)               inspect_msi "$asset" ;;
        *) warn "Unknown asset type: $asset" ;;
    esac
done

verify_checksums

section "Summary"
ok "Inspection complete. Use this output as the verification baseline."
echo
echo "Expected asset contract:"
echo "  Linux  tar.gz: top-level files 'KatanA', 'kdv-office-worker'"
echo "  Win    zip   : top-level files 'KatanA.exe', 'kdv-office-worker.exe'"
echo "  macOS  zip   : app bundle with 'KatanA' and 'kdv-office-worker'"
echo
echo "If actual entries diverge from the contract, file it under"
echo "  scripts/release/check-release-asset-contract.sh"
echo "or fix the packaging scripts (scripts/build/package-*.sh)."
