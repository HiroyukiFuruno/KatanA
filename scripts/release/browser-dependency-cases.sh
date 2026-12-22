pass_dir="$TMP_ROOT/pass"
write_fixture "$pass_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
expect_accept "published browser dependency lines and patch floors" "$pass_dir"

future_kdv_patch_dir="$TMP_ROOT/future-kdv-patch"
write_fixture "$future_kdv_patch_dir" '"0.5.3"' '"0.4.15"' 0.5.3 0.4.15 true 0
expect_reject "KDV patch beyond the v0.22.38 release contract" "$future_kdv_patch_dir"

future_kdv_line_dir="$TMP_ROOT/future-kdv-line"
write_fixture "$future_kdv_line_dir" '"0.6.0"' '"0.4.15"' 0.6.0 0.4.15 true 0
expect_reject "incompatible KDV release line" "$future_kdv_line_dir"

stale_kdv_lock_dir="$TMP_ROOT/stale-kdv-lock"
write_fixture "$stale_kdv_lock_dir" '"0.5.2"' '"0.4.15"' 0.4.2 0.4.15 true 0
expect_reject "stale KDV dependency patch" "$stale_kdv_lock_dir"

stale_krr_lock_dir="$TMP_ROOT/stale-krr-lock"
write_fixture "$stale_krr_lock_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.14 true 0
expect_reject "stale KRR dependency patch" "$stale_krr_lock_dir"

stale_acceptance_lock_dir="$TMP_ROOT/stale-acceptance-lock"
write_fixture "$stale_acceptance_lock_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$stale_acceptance_lock_dir/scripts/screenshot/Cargo.lock" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
path.write_text(path.read_text().replace('version = "0.5.2"', 'version = "0.4.2"', 1))
PY
expect_reject "stale headless acceptance dependency patch" "$stale_acceptance_lock_dir"

missing_checksum_dir="$TMP_ROOT/missing-checksum"
write_fixture "$missing_checksum_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
python3 - "$missing_checksum_dir/Cargo.lock" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
lines = [line for line in path.read_text().splitlines() if not line.startswith("checksum =")]
path.write_text("\n".join(lines) + "\n")
PY
expect_reject "missing crates.io checksum" "$missing_checksum_dir"

old_dependency_dir="$TMP_ROOT/old-dependency"
write_fixture "$old_dependency_dir" '"0.2.8"' '"0.3.8"' 0.2.8 0.3.8 true 0
expect_reject "old static dependency lines" "$old_dependency_dir"

stale_manifest_dir="$TMP_ROOT/stale-manifest"
write_fixture "$stale_manifest_dir" '"0.4.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
expect_reject "manifest permits stale dependency patches" "$stale_manifest_dir"

path_dependency_dir="$TMP_ROOT/path-dependency"
write_fixture "$path_dependency_dir" '{ version = "0.5.2", path = "../kdv" }' '"0.4.15"' 0.5.2 0.4.15 true 0
expect_reject "local path dependency" "$path_dependency_dir"

git_dependency_dir="$TMP_ROOT/git-dependency"
write_fixture "$git_dependency_dir" '"0.5.2"' '{ version = "0.4.15", git = "https://example.invalid/krr" }' 0.5.2 0.4.15 true 0
expect_reject "git dependency" "$git_dependency_dir"

patch_override_dir="$TMP_ROOT/patch-override"
write_fixture "$patch_override_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
cat >>"$patch_override_dir/Cargo.toml" <<'EOF'

[patch.crates-io]
katana-document-viewer = { path = "../kdv" }
EOF
expect_reject "patch override" "$patch_override_dir"

cargo_config_override_dir="$TMP_ROOT/cargo-config-override"
write_fixture "$cargo_config_override_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0
mkdir -p "$cargo_config_override_dir/.cargo"
cat >"$cargo_config_override_dir/.cargo/config.toml" <<'EOF'
[patch.crates-io]
katana-render-runtime = { path = "../krr" }
EOF
expect_reject "cargo config patch override" "$cargo_config_override_dir"

non_registry_dir="$TMP_ROOT/non-registry"
write_fixture "$non_registry_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 0 'git+https://example.invalid/runtime'
expect_reject "non-registry lock source" "$non_registry_dir"

missing_spec_dir="$TMP_ROOT/missing-spec"
write_fixture "$missing_spec_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 false 0
expect_reject "missing browser OpenSpec contract" "$missing_spec_dir"

runtime_failure_dir="$TMP_ROOT/runtime-failure"
write_fixture "$runtime_failure_dir" '"0.5.2"' '"0.4.15"' 0.5.2 0.4.15 true 1
expect_reject "packaged runtime contract failure" "$runtime_failure_dir"
