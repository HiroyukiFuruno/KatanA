# =============================================================================
header "cargo-llvm-cov"

if cargo llvm-cov --version &>/dev/null; then
  success "cargo-llvm-cov is already installed ($(cargo llvm-cov --version))"
else
  info "Installing cargo-llvm-cov..."
  cargo install cargo-llvm-cov --locked
  success "cargo-llvm-cov installed"
fi

# =============================================================================
# 6. cargo-watch
# =============================================================================
header "cargo-watch"

if cargo watch --version &>/dev/null; then
  success "cargo-watch is already installed ($(cargo watch --version))"
else
  info "Installing cargo-watch..."
  cargo install cargo-watch --locked
  success "cargo-watch installed"
fi

# =============================================================================
# 7. cargo-outdated
# =============================================================================
header "cargo-outdated"

if cargo outdated --version &>/dev/null; then
  success "cargo-outdated is already installed ($(cargo outdated --version))"
else
  info "Installing cargo-outdated..."
  cargo install cargo-outdated --locked
  success "cargo-outdated installed"
fi

# =============================================================================
# 8. cargo-bloat
# =============================================================================
header "cargo-bloat"

if cargo bloat --version &>/dev/null; then
  success "cargo-bloat is already installed ($(cargo bloat --version))"
else
  info "Installing cargo-bloat..."
  cargo install cargo-bloat --locked
  success "cargo-bloat installed"
fi

# =============================================================================
# 8b. cargo-bundle
# =============================================================================
header "cargo-bundle"

if cargo bundle --version &>/dev/null; then
  success "cargo-bundle is already installed ($(cargo bundle --version))"
else
  info "Installing cargo-bundle..."
  cargo install cargo-bundle
  success "cargo-bundle installed"
fi

# =============================================================================
# 8c. cargo-sweep
# =============================================================================
header "cargo-sweep"

if cargo sweep --version &>/dev/null; then
  success "cargo-sweep is already installed ($(cargo sweep --version))"
else
  info "Installing cargo-sweep..."
  cargo install cargo-sweep --locked
  success "cargo-sweep installed"
fi

# =============================================================================
# 8d. git-cliff
# =============================================================================
header "git-cliff"

if command -v git-cliff &>/dev/null; then
  success "git-cliff is already installed ($(git-cliff --version))"
else
  info "Installing git-cliff..."
  cargo install git-cliff
  success "git-cliff installed"
fi

# =============================================================================
# 9. tokei
# =============================================================================
header "tokei"

if command -v tokei &>/dev/null; then
  success "tokei is already installed ($(tokei --version))"
else
  info "Installing tokei via Homebrew..."
  brew install tokei
  success "tokei installed ($(tokei --version))"
fi

# =============================================================================
# 10. lefthook
# =============================================================================
header "lefthook"

if command -v lefthook &>/dev/null; then
  success "lefthook is already installed ($(lefthook version))"
else
  info "Installing lefthook via Homebrew..."
  brew install lefthook
  success "lefthook installed ($(lefthook version))"
fi

# =============================================================================
# 10b. create-dmg
# =============================================================================
header "create-dmg"

if command -v create-dmg &>/dev/null; then
  success "create-dmg is already installed ($(create-dmg --version 2>&1 | head -1))"
else
  info "Installing create-dmg via Homebrew..."
  brew install create-dmg
  success "create-dmg installed"
fi

# Install hooks into the repo (idempotent)
if [[ -f "lefthook.yml" ]]; then
  info "Registering lefthook hooks in this repository..."
  # Lefthook再生成に失敗しても検証済みdispatcherをownerとして復元する。
  python3 -B "${REPO_ROOT}/scripts/release/setup_hooks.py" \
    --repository "${KATANA_RELEASE_REPO}"
  success "lefthook hooks installed (pre-commit + pre-push)"
else
  warn "lefthook.yml not found in current directory — skipping hook registration."
  warn "Run 'lefthook install' from the project root when ready."
fi

prompt_skill_copy_layout

# =============================================================================
