#!/bin/zsh
# =============================================================================
# KatanA — Development Environment Setup
# =============================================================================
# This script installs and configures all tools required to develop KatanA:
#
#   - Homebrew        : macOS package manager
#   - git             : Latest Git (via Homebrew)
#   - just            : Task runner for local development and CI/CD
#   - rustup          : Rust toolchain manager
#   - Rust stable     : Compiler + clippy + rustfmt + llvm-tools-preview
#   - cargo-llvm-cov  : Code coverage (used in CI / pre-push gate)
#   - cargo-watch     : Auto-rebuild / auto-test on file changes
#   - cargo-outdated  : Detect stale Cargo dependencies
#   - cargo-bloat     : Analyse binary size (just bloat)
#   - cargo-bundle    : macOS .app bundle packaging
#   - cargo-sweep     : Clean up unused build artifacts
#   - tokei           : Count lines of source code (just loc)
#   - lefthook        : Git hooks runner (pre-commit / pre-push)
#   - create-dmg      : macOS .dmg installer builder
#   - rtk             : AI context-aware CLI proxy (mandatory for agents)
#   - Optional AI skill copies from `.agents/skills` to other agent layouts
#
# =============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "$0")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/../.." && pwd)"
CANONICAL_SKILLS_DIR="${REPO_ROOT}/.agents/skills"
KATANA_RELEASE_REPO="${KATANA_RELEASE_REPO:-HiroyukiFuruno/KatanA}"

cd "${REPO_ROOT}"

source "${SCRIPT_DIR}/setup_helpers.sh"
source "${SCRIPT_DIR}/setup_install_core.sh"
source "${SCRIPT_DIR}/setup_optional_tools.sh"
