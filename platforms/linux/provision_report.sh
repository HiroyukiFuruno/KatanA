log "Provisioning complete."
printf 'brew: '
command -v brew || true
brew --version | head -n 1 || true
printf 'java: '
command -v java || true
java -version 2>&1 | sed -n '1,2p' || true
printf 'rustc: '
command -v rustc || true
rustc --version || true
printf 'cargo-sweep: '
cargo sweep --version || true
