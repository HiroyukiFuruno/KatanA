#!/bin/zsh
set -euo pipefail

source "${0:A:h}/clear-git-environment.zsh"

RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
BOLD='\033[1m'
RESET='\033[0m'

info()    { echo "${CYAN}[INFO]${RESET}  $*"; }
success() { echo "${GREEN}[OK]${RESET}    $*"; }
error()   { echo "${RED}[ERROR]${RESET} $*" >&2; }
header()  { echo "\n${BOLD}${CYAN}==> $*${RESET}"; }

VERSION=${1:-}
TASK_GATE_MODE=${KATANA_OPENSPEC_TASK_GATE:-}

if [[ -z "$VERSION" ]]; then
    error "VERSION is required. Usage: scripts/release/preflight.sh x.y.z"
    exit 1
fi

# Strip leading 'v' if present
VERSION="${VERSION#v}"
if [[ -z "$TASK_GATE_MODE" ]]; then
    if [[ "$VERSION" == "0.22.42" ]]; then
        TASK_GATE_MODE="automated-release"
    else
        TASK_GATE_MODE="strict"
    fi
fi

header "Preflight checks for v${VERSION}"
bash scripts/release/check-git-capability.sh
# 1. Release flow ownership contract
info "1/14 Verifying release flow ownership contract..."
python3 scripts/release/test-release-flow-contract.py
python3 -B scripts/release/test-classify-release-change.py
python3 -B scripts/release/test-release-control-gate.py
python3 -B scripts/release/test_ci_run_receipt.py
python3 -B scripts/release/test_cleanup_opt_in.py
python3 -B scripts/release/test_check_openspec_phase_47.py
python3 -B scripts/release/test_publication_records_47.py
python3 -B scripts/release/test-postpublication-source-binding.py
python3 -B scripts/release/test-postpublication-run-admission.py
python3 scripts/release/test-windows-registry-cache-contract.py
python3 scripts/release/test-commit-issue-reference.py
python3 scripts/release/test-issue-reference-live.py
# WHY: 初回ビルドを実行時間の上限に含めず、既存の判定処理だけを30秒で検査する。
cargo build --locked --offline --quiet -p katana-linter --bin dependency-contract
python3 -m unittest discover -s scripts/release -p 'test_*.py'
success "Release flow ownership contract is enforced."

# 2. Version Increment Contract
info "2/14 Verifying version increment contract..."
bash scripts/release/test-version-increment.sh
success "Version increment contract is enforced."

# 3. Post-merge CI gate contract
info "3/14 Verifying post-merge CI gate contract..."
bash scripts/release/test-version-bump-ci-gate-contract.sh
success "Post-merge CI gate covers the full three-platform release window."

# 4. Browser-equivalent HTML release contract
info "4/14 Verifying browser-equivalent HTML release contract..."
bash scripts/release/test-html-browser-release-contract.sh
if [[ "$VERSION" == "0.22.38" ]]; then
    scripts/release/check-html-browser-release-contract.sh "$VERSION"
fi
success "Browser-equivalent HTML release contract is enforced."

# 5. Multi-format document release contract
info "5/14 Verifying multi-format document release contract..."
python3 scripts/release/check-multi-format-document-contract.py --self-test
python3 -m unittest discover -s scripts/screenshot -p 'test_*.py'
if [[ "$VERSION" == "0.22.41" ]]; then
    python3 scripts/release/check-multi-format-document-contract.py "$VERSION"
fi
success "Multi-format document ownership and packaging contract is enforced."

# 6. Published renderer dependency graph
info "6/14 Verifying published renderer dependency graph..."
python3 scripts/release/test-render-dependency-contract.py
python3 scripts/release/check-render-dependency-contract.py
success "Renderer dependencies are registry-published, exact, and use one V8 runtime."

# 7. Dependency and source supply chain
info "7/14 Verifying dependency advisories, licenses, and sources..."
bash scripts/ci/check-supply-chain.sh
success "Dependency advisories, licenses, and sources satisfy policy."

# 8. Release Asset Inspector Validation
info "8/14 Verifying release asset inspector..."
bash scripts/dev/test-inspect-release-asset.sh
bash scripts/release/test-packaged-startup-contract.sh
bash scripts/release/test-collect-artifacts.sh
success "Release asset inspector preserves bundle paths."

# 9. macOS Coverage Linker Concurrency
info "9/14 Verifying macOS coverage linker concurrency..."
bash scripts/release/test-macos-coverage-contract.sh
bash scripts/release/check-macos-coverage-contract.sh
python3 scripts/ci/check-document-surface-coverage.py --self-test
success "macOS coverage linker concurrency is constrained."

# 10. Artifact Naming Validation
info "10/14 Verifying Cargo.toml version..."
CARGO_VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)"/\1/')
if [[ "$CARGO_VERSION" != "$VERSION" ]]; then
    error "Cargo.toml version ($CARGO_VERSION) does not match target release version ($VERSION)."
    exit 1
fi
success "Cargo.toml version matches."

info "11/14 Verifying Info.plist version..."
PLIST_VERSION=$(awk '/CFBundleShortVersionString/{getline; gsub(/.*<string>v?|<\/string>.*/, ""); print}' crates/katana-ui/Info.plist | xargs)
if [[ "$PLIST_VERSION" != "$VERSION" ]]; then
    error "Info.plist CFBundleShortVersionString ($PLIST_VERSION) does not match target release version ($VERSION)."
    exit 1
fi
success "Info.plist version matches."

# 11. CHANGELOG Validation
info "12/14 Validating CHANGELOG via AST Linter..."
if ! cargo test -p katana-linter --test ast_linter ast_linter_changelog_contains_current_workspace_version -q >/dev/null 2>&1; then
    error "AST Linter failed: Version v${VERSION} not found in CHANGELOG.md."
    exit 1
fi
success "CHANGELOG.md contains notes for v${VERSION}."

if ! grep -q "^## \[${VERSION}\]" CHANGELOG.ja.md; then
    error "Version v${VERSION} not found in CHANGELOG.ja.md."
    exit 1
fi
success "CHANGELOG.ja.md contains notes for v${VERSION}."

# 12. Linuxbrew Formula Validation
info "13/14 Verifying Linuxbrew formula contract..."
scripts/release/check-linuxbrew-formula-contract.sh

# 13. OpenSpec Validation
info "14/14 Validating OpenSpec task completion..."
# WHY（日本語）: v0.22.42のdocument-fidelityはpost-変更名のため、版番号globだけでは公開前必須受入を見落とす。
EVIDENCE_PYTHON_ENV="tmp/release-evidence-python"
bash scripts/release/prepare-evidence-python.sh
"$EVIDENCE_PYTHON_ENV/bin/python" -B scripts/release/test_prepare_evidence_python.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-fidelity-release-gate.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-fidelity-divergence.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-fidelity-acceptance-evidence.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-host-acceptance.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-host-provenance-publication.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-host-v47.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-host-observation.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-host-version.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-v047-canonical-reference.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-published-artifact-identity.py
"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/check-document-fidelity-release-gate.py "$VERSION" "$TASK_GATE_MODE"
VERSION_DASHED=$(echo "$VERSION" | tr '.' '-')
if [[ "$VERSION" == "0.22.47" ]]; then
    if ! python3 -B scripts/release/check-v047-task-location.py "$TASK_GATE_MODE"; then
        error "v0.22.47 canonical task location is invalid for $TASK_GATE_MODE."
        exit 1
    fi
fi
for CHANGE_DIR in openspec/changes/v${VERSION_DASHED}-*(N); do
    if [[ -d "$CHANGE_DIR" ]]; then
        CHANGE_NAME=$(basename "$CHANGE_DIR")
        if [[ -f "$CHANGE_DIR/tasks.md" ]]; then
            TASK_GATE_ARGS=()
            if [[ "$TASK_GATE_MODE" == "pr-bootstrap" && "$CHANGE_NAME" == "v0-22-38-multi-format-document-viewer" ]]; then
                TASK_GATE_ARGS=(
                    --allow 5.7
                    --allow 7.5
                    --allow 7.6
                    --allow 7.7
                    --allow 8.2
                    --allow 8.4
                )
            elif [[ "$TASK_GATE_MODE" == "pr-bootstrap" && "$CHANGE_NAME" == "v0-22-39-office2pdf-official-intake" ]]; then
                TASK_GATE_ARGS=(
                    --allow 3.1
                    --allow 3.2
                    --allow 3.3
                    --allow 4.1
                )
            elif [[ "$TASK_GATE_MODE" == "release-artifact-pending" && "$CHANGE_NAME" == "v0-22-39-office2pdf-official-intake" ]]; then
                # Public release verification can only run after GitHub publishes assets.
                TASK_GATE_ARGS=(--allow 4.1)
            elif [[ "$TASK_GATE_MODE" == "post-release-evidence" && "$CHANGE_NAME" == "v0-22-39-office2pdf-official-intake" ]]; then
                # The post-release evidence change must have no incomplete OpenSpec tasks.
                TASK_GATE_ARGS=()
            elif [[ "$TASK_GATE_MODE" == "pr-bootstrap" && "$CHANGE_NAME" == "v0-22-40-pptx-external-hyperlink-intake" ]]; then
                # CI screenshots and public release evidence do not exist before the PR runs.
                TASK_GATE_ARGS=(--allow 3.3 --allow 4.2 --allow 4.3 --allow 5.1)
            elif [[ "$TASK_GATE_MODE" == "release-artifact-pending" && "$CHANGE_NAME" == "v0-22-40-pptx-external-hyperlink-intake" ]]; then
                # Public release verification can only run after GitHub publishes assets.
                TASK_GATE_ARGS=(--allow 5.1)
            elif [[ "$TASK_GATE_MODE" == "post-release-evidence" && "$CHANGE_NAME" == "v0-22-40-pptx-external-hyperlink-intake" ]]; then
                # The post-release evidence change must have no incomplete OpenSpec tasks.
                TASK_GATE_ARGS=()
            elif [[ "$CHANGE_NAME" == "v0-22-41-document-viewer-defects" ]] && \
                [[ "$TASK_GATE_MODE" == "pr-bootstrap" || \
                    "$TASK_GATE_MODE" == "release-artifact-pending" || \
                    "$TASK_GATE_MODE" == "post-release-evidence" ]]; then
                # v0.22.41 has no deferred task: all release modes enforce strict completion.
                TASK_GATE_ARGS=()
            elif [[ "$VERSION" == "0.22.47" && \
                "$CHANGE_NAME" == "v0-22-47-katana-contained-fixes" ]]; then
                if ! python3 scripts/release/check-openspec-task-phase.py \
                    "$VERSION" "$CHANGE_NAME" "$TASK_GATE_MODE" "$CHANGE_DIR/tasks.md"; then
                    error "OpenSpec change '$CHANGE_NAME' failed its exact $TASK_GATE_MODE phase gate."
                    exit 1
                fi
                success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE phase gate."
                continue
            elif [[ "$VERSION" == "0.22.46" && \
                "$CHANGE_NAME" == "v0-22-46-startup-png-regex" ]]; then
                if ! python3 scripts/release/check-openspec-task-phase.py \
                    "$VERSION" "$CHANGE_NAME" "$TASK_GATE_MODE" "$CHANGE_DIR/tasks.md"; then
                    error "OpenSpec change '$CHANGE_NAME' failed its exact $TASK_GATE_MODE phase gate."
                    exit 1
                fi
                success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE phase gate."
                continue
            elif [[ "$VERSION" == "0.22.45" ]] && \
                [[ "$CHANGE_NAME" == "v0-22-45-update-storage-preflight" || \
                    "$CHANGE_NAME" == "v0-22-45-build-identity" ]]; then
                if ! python3 scripts/release/check-openspec-task-phase.py \
                    "$VERSION" "$CHANGE_NAME" "$TASK_GATE_MODE" "$CHANGE_DIR/tasks.md"; then
                    error "OpenSpec change '$CHANGE_NAME' failed its exact $TASK_GATE_MODE phase gate."
                    exit 1
                fi
                success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE phase gate."
                continue
            elif [[ "$VERSION" == "0.22.44" && \
                "$CHANGE_NAME" == "v0-22-44-document-loading-input-regressions" ]]; then
                if ! python3 scripts/release/check-openspec-task-phase.py \
                    "$VERSION" "$CHANGE_NAME" "$TASK_GATE_MODE" "$CHANGE_DIR/tasks.md"; then
                    error "OpenSpec change '$CHANGE_NAME' failed its exact $TASK_GATE_MODE phase gate."
                    exit 1
                fi
                success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE phase gate."
                continue
            elif [[ "$VERSION" == "0.22.43" && \
                "$CHANGE_NAME" == "v0-22-43-document-ui-regressions" ]]; then
                if ! python3 scripts/release/check-openspec-task-phase.py \
                    "$VERSION" "$CHANGE_NAME" "$TASK_GATE_MODE" "$CHANGE_DIR/tasks.md"; then
                    error "OpenSpec change '$CHANGE_NAME' failed its exact $TASK_GATE_MODE phase gate."
                    exit 1
                fi
                success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE phase gate."
                continue
            elif [[ "$TASK_GATE_MODE" != "strict" ]]; then
                error "Unsupported OpenSpec task gate mode: $TASK_GATE_MODE"
                exit 2
            fi
            if ! python3 scripts/release/check-openspec-task-completion.py \
                "$CHANGE_DIR/tasks.md" "${TASK_GATE_ARGS[@]}"; then
                error "OpenSpec change '$CHANGE_NAME' has incomplete tasks outside the permitted PR evidence phase."
                exit 1
            fi
            success "OpenSpec change '$CHANGE_NAME' satisfies the $TASK_GATE_MODE task gate."
        fi
    fi
done

success "All preflight checks passed for v${VERSION}!"
