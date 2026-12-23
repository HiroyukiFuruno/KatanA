# 11. nvm & Node.js
# =============================================================================
header "nvm & Node.js"

export NVM_DIR="$HOME/.nvm"
if [ -s "$NVM_DIR/nvm.sh" ]; then
  success "nvm is already installed"
  source "$NVM_DIR/nvm.sh"
else
  info "Installing nvm..."
  curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.1/install.sh | bash
  source "$NVM_DIR/nvm.sh"
  success "nvm installed"
fi

if command -v node &>/dev/null && node -v | grep -q 'v24'; then
  success "Node.js v24 is already installed ($(node -v))"
else
  info "Installing Node.js v24 (LTS)..."
  nvm install 24
  nvm use 24
  nvm alias default 24
  success "Node.js installed ($(node -v))"
fi

# =============================================================================
# 12. OpenSpec
# =============================================================================
header "OpenSpec"

if command -v openspec &>/dev/null; then
  success "OpenSpec CLI is already installed ($(openspec --version))"
else
  info "Installing OpenSpec CLI globally..."
  npm install -g @fission-ai/openspec
  success "OpenSpec CLI installed"
fi

if [[ -f ".openspec.yaml" || -f "openspec.yaml" || -d "openspec" ]]; then
  success "OpenSpec is already initialized in this repository"
else
  info "Initializing OpenSpec..."
  npx @fission-ai/openspec init --yes || true
  success "OpenSpec initialized"
fi

# =============================================================================
# 13. rtk
# =============================================================================
header "rtk"

if command -v rtk &>/dev/null; then
  success "rtk is already installed ($(rtk --version))"
else
  info "Installing rtk CLI globally..."
  npm install -g @fission-ai/rtk
  success "rtk CLI installed"
fi

# =============================================================================
# Summary
# =============================================================================
echo ""
echo "${BOLD}${GREEN}╔══════════════════════════════════════════════════════════════╗${RESET}"
echo "${BOLD}${GREEN}║                 Setup complete! 🎉                           ║${RESET}"
echo "${BOLD}${GREEN}╚══════════════════════════════════════════════════════════════╝${RESET}"
echo ""
echo "Installed tools:"
echo "  brew         $(brew --version | head -1)"
echo "  git          $(git --version)"
echo "  just         $(just --version)"
echo "  rustc        $(rustc --version)"
echo "  cargo        $(cargo --version)"
echo "  clippy       $(cargo clippy --version)"
echo "  rustfmt      $(rustfmt --version)"
echo "  llvm-cov     $(cargo llvm-cov --version)"
echo "  cargo-watch  $(cargo watch --version)"
echo "  cargo-sweep  $(cargo sweep --version)"
echo "  tokei        $(tokei --version)"
echo "  lefthook     $(lefthook version)"
echo "  openspec     $(openspec --version)"
echo "  rtk          $(rtk --version)"
echo ""
echo "Next steps:"
echo "  just build        # Build the workspace"
echo "  just test         # Run the local default test selection"
echo "  just check        # Run the fast verification gate"
echo ""
echo "${YELLOW}Note:${RESET} If 'cargo' commands are not found, restart your shell or run:"
echo "  source \"\${HOME}/.cargo/env\""
echo ""
