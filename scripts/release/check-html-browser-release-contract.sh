#!/bin/bash
set -euo pipefail

error() { printf '[ERROR] %s\n' "$*" >&2; }
success() { printf '[OK]    %s\n' "$*"; }

TARGET_VERSION=${1:-}
if [[ -z "$TARGET_VERSION" ]]; then
    error "Target version is required."
    exit 1
fi
TARGET_VERSION="${TARGET_VERSION#v}"

if [[ "$TARGET_VERSION" != "0.22.38" ]]; then
    error "The browser-equivalent HTML release contract applies only to v0.22.38; received v${TARGET_VERSION}."
    exit 1
fi

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT_DIR=${KATANA_RELEASE_ROOT:-$(cd "${SCRIPT_DIR}/../.." && pwd)}
CARGO_TOML=${KATANA_CARGO_TOML:-${ROOT_DIR}/Cargo.toml}
CARGO_LOCK=${KATANA_CARGO_LOCK:-${ROOT_DIR}/Cargo.lock}
CARGO_CONFIG=${KATANA_CARGO_CONFIG:-${ROOT_DIR}/.cargo/config.toml}
HTML_SPEC=${KATANA_HTML_SPEC:-${ROOT_DIR}/openspec/specs/html-file-preview/spec.md}
RUNTIME_GUARD=${KATANA_HTML_RUNTIME_CONTRACT_GUARD:-${ROOT_DIR}/scripts/release/check-html-browser-runtime-contract.sh}
ACCEPTANCE_REQUEST=${KATANA_HTML_ACCEPTANCE_REQUEST:-${ROOT_DIR}/scripts/screenshot/examples/v0-22-36-html-headless-preview.json}
IMAGE_CONTROLS_REQUEST=${KATANA_IMAGE_CONTROLS_REQUEST:-${ROOT_DIR}/scripts/screenshot/examples/v0-22-36-light-image-controls.json}
ACCEPTANCE_INDEX=${KATANA_HTML_ACCEPTANCE_INDEX:-${ROOT_DIR}/scripts/screenshot/fixtures/v0-22-36-html-browser/index.html}
ACCEPTANCE_LINKED=${KATANA_HTML_ACCEPTANCE_LINKED:-${ROOT_DIR}/scripts/screenshot/fixtures/v0-22-36-html-browser/linked-panel.html}
ACCEPTANCE_STYLE=${KATANA_HTML_ACCEPTANCE_STYLE:-${ROOT_DIR}/scripts/screenshot/fixtures/v0-22-36-html-browser/style.css}
ACCEPTANCE_SCRIPT=${KATANA_HTML_ACCEPTANCE_SCRIPT:-${ROOT_DIR}/scripts/screenshot/fixtures/v0-22-36-html-browser/actions.js}
ACCEPTANCE_IMAGE=${KATANA_HTML_ACCEPTANCE_IMAGE:-${ROOT_DIR}/scripts/screenshot/fixtures/v0-22-36-html-browser/resource-image.svg}
ACCEPTANCE_RUNNER=${KATANA_HTML_ACCEPTANCE_RUNNER:-${ROOT_DIR}/scripts/screenshot/src/main.rs}
ACCEPTANCE_CARGO_TOML=${KATANA_HTML_ACCEPTANCE_CARGO_TOML:-${ROOT_DIR}/scripts/screenshot/Cargo.toml}
ACCEPTANCE_CARGO_LOCK=${KATANA_HTML_ACCEPTANCE_CARGO_LOCK:-${ROOT_DIR}/scripts/screenshot/Cargo.lock}

for required_file in "$CARGO_TOML" "$CARGO_LOCK" "$HTML_SPEC" "$ACCEPTANCE_REQUEST" "$IMAGE_CONTROLS_REQUEST" "$ACCEPTANCE_INDEX" "$ACCEPTANCE_LINKED" "$ACCEPTANCE_STYLE" "$ACCEPTANCE_SCRIPT" "$ACCEPTANCE_IMAGE" "$ACCEPTANCE_RUNNER" "$ACCEPTANCE_CARGO_TOML" "$ACCEPTANCE_CARGO_LOCK"; do
    if [[ ! -r "$required_file" ]]; then
        error "Required HTML browser release contract file is missing: ${required_file}"
        exit 1
    fi
done

if [[ -z "${KATANA_RELEASE_ROOT:-}" ]] &&
    git -C "$ROOT_DIR" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    acceptance_lock_relative=${ACCEPTANCE_CARGO_LOCK#"${ROOT_DIR}/"}
    if ! git -C "$ROOT_DIR" ls-files --error-unmatch "$acceptance_lock_relative" >/dev/null 2>&1; then
        error "Headless acceptance Cargo.lock must be tracked: ${acceptance_lock_relative}"
        exit 1
    fi
fi

if grep -Eq 'executor_native|native_window|--native-window' "$ACCEPTANCE_RUNNER"; then
    error "v0.22.38 acceptance runner must remain headless-only."
    exit 1
fi

if ! python3 -B "$SCRIPT_DIR/browser_request_contract.py" "$ACCEPTANCE_REQUEST" "$ACCEPTANCE_INDEX" "$ACCEPTANCE_LINKED" "$ACCEPTANCE_STYLE" "$ACCEPTANCE_SCRIPT" "$ACCEPTANCE_IMAGE"
then
    error "Interactive headless evidence contract is incomplete."
    exit 1
fi

if ! python3 -B "$SCRIPT_DIR/image_controls_contract.py" "$IMAGE_CONTROLS_REQUEST"
then
    error "Light image controls and fullscreen pan evidence contract is incomplete."
    exit 1
fi

if ! python3 -B "$SCRIPT_DIR/browser_dependencies.py" "$CARGO_TOML" "$CARGO_LOCK" "$CARGO_CONFIG" "$ACCEPTANCE_CARGO_TOML" "$ACCEPTANCE_CARGO_LOCK"
then
    error "KDV/KRR dependency contract is not release-ready."
    exit 1
fi

required_markers=(
    "Browser-equivalent HTML session is the only interactive preview path"
    "The system MUST NOT fall back to static HTML rendering"
    "v0.22.38 release must prove the published browser chain"
    'resolved version of KDV `0.5.2` and minimum KRR `0.4.15`'
    "raw KRR frame pixels"
)
for marker in "${required_markers[@]}"; do
    if ! grep -Fq "$marker" "$HTML_SPEC"; then
        error "Canonical HTML OpenSpec is missing required contract: ${marker}"
        exit 1
    fi
done

if [[ ! -x "$RUNTIME_GUARD" ]]; then
    error "Packaged HTML browser runtime contract guard is missing or not executable: ${RUNTIME_GUARD}"
    exit 1
fi
if ! "$RUNTIME_GUARD" "$TARGET_VERSION"; then
    error "Packaged HTML browser runtime contract failed for v${TARGET_VERSION}."
    exit 1
fi

success "Browser-equivalent HTML release contract is satisfied for v${TARGET_VERSION}."
