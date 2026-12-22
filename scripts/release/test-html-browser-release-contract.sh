#!/bin/bash
set -euo pipefail

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
GUARD=${ROOT_DIR}/scripts/release/check-html-browser-release-contract.sh
TMP_ROOT=$(mktemp -d)
trap 'rm -rf "$TMP_ROOT"' EXIT

source "$ROOT_DIR/scripts/release/browser-test-fixture.sh"
write_fixture() {
    local directory=$1
    local viewer_dependency=$2
    local runtime_dependency=$3
    local viewer_lock_version=$4
    local runtime_lock_version=$5
    local include_markers=$6
    local runtime_guard_result=$7
    local lock_source=${8:-registry+https://github.com/rust-lang/crates.io-index}

    mkdir -p \
        "$directory/openspec/specs/html-file-preview" \
        "$directory/scripts/release" \
        "$directory/scripts/screenshot/examples" \
        "$directory/scripts/screenshot/fixtures/v0-22-36-html-browser" \
        "$directory/scripts/screenshot/src"
    cat >"$directory/Cargo.toml" <<EOF
[workspace]

[workspace.dependencies]
katana-document-viewer = ${viewer_dependency}
katana-render-runtime = ${runtime_dependency}
EOF
    cat >"$directory/Cargo.lock" <<EOF
version = 4

[[package]]
name = "katana-document-viewer"
version = "${viewer_lock_version}"
source = "${lock_source}"
checksum = "0000000000000000000000000000000000000000000000000000000000000000"

[[package]]
name = "katana-render-runtime"
version = "${runtime_lock_version}"
source = "${lock_source}"
checksum = "1111111111111111111111111111111111111111111111111111111111111111"
EOF
    cat >"$directory/scripts/screenshot/Cargo.toml" <<'EOF'
[workspace]
EOF
    cp "$directory/Cargo.lock" "$directory/scripts/screenshot/Cargo.lock"
    if [[ "$include_markers" == "true" ]]; then
        cat >"$directory/openspec/specs/html-file-preview/spec.md" <<'EOF'
### Requirement: Browser-equivalent HTML session is the only interactive preview path
The system MUST NOT fall back to static HTML rendering when the browser session cannot start.
### Requirement: v0.22.38 release must prove the published browser chain
The resolved version of KDV `0.5.2` and minimum KRR `0.4.15` is required.
Headless evidence must prove raw KRR frame pixels independently.
EOF
    else
        printf '%s\n' '# HTML preview without the browser contract' >"$directory/openspec/specs/html-file-preview/spec.md"
    fi
    cat >"$directory/scripts/release/check-html-browser-runtime-contract.sh" <<EOF
#!/bin/bash
exit ${runtime_guard_result}
EOF
    chmod +x "$directory/scripts/release/check-html-browser-runtime-contract.sh"
    printf '%s\n' 'mod executor_harness;' >"$directory/scripts/screenshot/src/main.rs"
    write_browser_assets "$directory"
}

expect_accept() {
    local name=$1
    local directory=$2
    if ! KATANA_RELEASE_ROOT="$directory" bash "$GUARD" 0.22.38 >/dev/null; then
        printf '[ERROR] Expected fixture to pass: %s\n' "$name" >&2
        exit 1
    fi
}

expect_reject() {
    local name=$1
    local directory=$2
    local version=${3:-0.22.38}
    if KATANA_RELEASE_ROOT="$directory" bash "$GUARD" "$version" >/dev/null 2>&1; then
        printf '[ERROR] Expected fixture to fail: %s\n' "$name" >&2
        exit 1
    fi
}

source "$ROOT_DIR/scripts/release/browser-dependency-cases.sh"
source "$ROOT_DIR/scripts/release/browser-interaction-cases.sh"
source "$ROOT_DIR/scripts/release/browser-navigation-cases.sh"

forbidden_runtime_source_dir="$TMP_ROOT/forbidden-runtime-source"
mkdir -p "$forbidden_runtime_source_dir"
printf '%s\n' 'const RUNTIME: &str = "Chromium";' >"$forbidden_runtime_source_dir/runtime.rs"
if KATANA_HTML_UI_SOURCE_ROOT="$forbidden_runtime_source_dir" \
    bash "$ROOT_DIR/scripts/release/check-html-browser-runtime-contract.sh" 0.22.38 \
    >/dev/null 2>&1; then
    printf '[ERROR] Runtime contract accepted an external browser source marker.\n' >&2
    exit 1
fi

forbidden_runtime_manifest="$TMP_ROOT/forbidden-runtime-Cargo.toml"
printf '%s\n' '[dependencies]' 'fantoccini = "0.22"' >"$forbidden_runtime_manifest"
if KATANA_HTML_RUNTIME_MANIFESTS="$forbidden_runtime_manifest" \
    bash "$ROOT_DIR/scripts/release/check-html-browser-runtime-contract.sh" 0.22.38 \
    >/dev/null 2>&1; then
    printf '[ERROR] Runtime contract accepted an external browser dependency.\n' >&2
    exit 1
fi

split_url_source_dir="$TMP_ROOT/split-url-source"
mkdir -p "$split_url_source_dir/url_source"
printf '%s\n' \
    'fn apply_fetched_url_source() {}' \
    'enum Source { Html }' \
    'const MARKER: &str = "FetchedUrlSource::Html(source)";' \
    >"$split_url_source_dir/url_source.rs"
printf '%s\n' \
    'fn apply(source: Source) {' \
    '    replace_html_document(source, document_path, None);' \
    '}' \
    >"$split_url_source_dir/url_source/document.rs"
if ! KATANA_HTML_URL_SOURCE="$split_url_source_dir/url_source.rs" \
    KATANA_HTML_URL_SOURCE_DOCUMENT="$split_url_source_dir/url_source/document.rs" \
    bash "$ROOT_DIR/scripts/release/check-html-browser-runtime-contract.sh" 0.22.38 \
    >/dev/null; then
    printf '[ERROR] Runtime contract rejected split URL source modules.\n' >&2
    exit 1
fi
printf '%s\n' 'fn apply(source: Source) {}' \
    >"$split_url_source_dir/url_source/document.rs"
if KATANA_HTML_URL_SOURCE="$split_url_source_dir/url_source.rs" \
    KATANA_HTML_URL_SOURCE_DOCUMENT="$split_url_source_dir/url_source/document.rs" \
    bash "$ROOT_DIR/scripts/release/check-html-browser-runtime-contract.sh" 0.22.38 \
    >/dev/null 2>&1; then
    printf '[ERROR] Runtime contract accepted split URL source modules without delivery.\n' >&2
    exit 1
fi

if ! bash "$ROOT_DIR/scripts/release/check-html-browser-runtime-contract.sh" 0.22.38 >/dev/null; then
    printf '[ERROR] KatanA interactive HTML runtime contract failed.\n' >&2
    exit 1
fi

if ! grep -Fq 'bash scripts/release/test-html-browser-release-contract.sh' "$ROOT_DIR/scripts/release/preflight.sh"; then
    printf '[ERROR] preflight.sh does not execute the HTML browser contract regression.\n' >&2
    exit 1
fi
if ! grep -Fq 'scripts/release/check-html-browser-release-contract.sh "$VERSION"' "$ROOT_DIR/scripts/release/preflight.sh"; then
    printf '[ERROR] preflight.sh does not execute the production HTML browser contract.\n' >&2
    exit 1
fi
if ! grep -Fq './scripts/release/preflight.sh "$TARGET_VERSION"' "$ROOT_DIR/scripts/release/check-pr-ready.sh"; then
    printf '[ERROR] check-pr-ready.sh does not execute preflight.sh.\n' >&2
    exit 1
fi

printf '[OK]    HTML browser release contract tests passed.\n'
