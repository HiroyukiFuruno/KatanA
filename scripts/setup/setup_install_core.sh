# ── Banner ────────────────────────────────────────────────────────────────────
echo ""
echo "${BOLD}${CYAN}╔══════════════════════════════════════════════════════════════╗${RESET}"
echo "${BOLD}${CYAN}║         KatanA — Development Environment Setup               ║${RESET}"
echo "${BOLD}${CYAN}╚══════════════════════════════════════════════════════════════╝${RESET}"
echo ""
echo "This script will check for and install the following:"
echo ""
echo "  ${BOLD}Package manager${RESET}"
echo "    • Homebrew"
echo ""
echo "  ${BOLD}Version control${RESET}"
echo "    • git (latest, via Homebrew)"
echo ""
echo "  ${BOLD}Task runner${RESET}"
echo "    • just"
echo ""
echo "  ${BOLD}Rust toolchain${RESET}"
echo "    • rustup"
echo "    • Rust stable (clippy + rustfmt + llvm-tools-preview)"
echo ""
echo "  ${BOLD}Cargo extensions${RESET}"
echo "    • cargo-llvm-cov  (coverage — pre-push gate: 100% line)"
echo "    • cargo-watch     (just watch / just watch-run)"
echo "    • cargo-outdated  (just outdated)"
echo "    • cargo-bloat     (just bloat)"
echo "    • cargo-bundle    (just package-mac)"
echo "    • cargo-sweep     (just sweep)"
echo ""
echo "  ${BOLD}Development utilities${RESET}"
echo "    • tokei           (just loc)"
echo "    • lefthook        (Git hooks: pre-commit + pre-push)"
echo "    • create-dmg      (just dmg)"
echo ""
echo "  ${BOLD}AI & Agent utilities${RESET}"
echo "    • rtk             (AI context-aware CLI proxy — mandatory)"
echo ""
echo "  ${BOLD}Optional AI agent setup${RESET}"
echo "    • Copy repository-local skills from .agents/skills to other agent layouts"
echo ""

if ! confirm "Proceed with the installation?"; then
  echo "Aborted."
  exit 0
fi

# =============================================================================
# 1. Homebrew
# =============================================================================
header "Homebrew"

if command -v brew &>/dev/null; then
  success "Homebrew is already installed ($(brew --version | head -1))"
else
  info "Installing Homebrew..."
  /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

  # Add Homebrew to PATH for Apple Silicon / Intel
  if [[ -f "/opt/homebrew/bin/brew" ]]; then
    eval "$(/opt/homebrew/bin/brew shellenv)"
  elif [[ -f "/usr/local/bin/brew" ]]; then
    eval "$(/usr/local/bin/brew shellenv)"
  fi

  success "Homebrew installed successfully"
fi

# Ensure brew is up-to-date
info "Updating Homebrew..."
brew update --quiet
success "Homebrew updated"

# =============================================================================
# 2. git
# =============================================================================
header "git"

if brew list git &>/dev/null; then
  success "git (Homebrew) is already installed ($(git --version))"
else
  info "Installing git via Homebrew..."
  brew install git
  success "git installed ($(git --version))"
fi

bash "${REPO_ROOT}/scripts/release/check-git-capability.sh"

# =============================================================================
# 2b. just
# =============================================================================
header "just"

if command -v just &>/dev/null; then
  success "just is already installed ($(just --version))"
else
  info "Installing just via Homebrew..."
  brew install just
  success "just installed ($(just --version))"
fi

# =============================================================================
# 3. rustup
# =============================================================================
header "rustup"

if command -v rustup &>/dev/null; then
  success "rustup is already installed ($(rustup --version 2>/dev/null | head -1))"
  info "Updating rustup..."
  rustup self update 2>/dev/null || warn "Could not self-update rustup (might be managed externally)"
else
  info "Installing rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path
  # Source the cargo env for the remainder of this script
  # shellcheck source=/dev/null
  source "${HOME}/.cargo/env"
  success "rustup installed"
fi

# Ensure cargo is on PATH for the rest of the script
if [[ -f "${HOME}/.cargo/env" ]]; then
  # shellcheck source=/dev/null
  source "${HOME}/.cargo/env"
fi

# =============================================================================
# 4. Rust stable toolchain + components
# =============================================================================
header "Rust stable toolchain"

info "Installing / updating Rust stable..."
rustup toolchain install stable --no-self-update
rustup default stable

info "Adding required components: clippy, rustfmt, llvm-tools-preview..."
rustup component add clippy rustfmt llvm-tools-preview

success "Rust toolchain ready ($(rustc --version))"

# =============================================================================
# 5. cargo-llvm-cov
source "${SCRIPT_DIR}/setup_install_dev_tools.sh"
