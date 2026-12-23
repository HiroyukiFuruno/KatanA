# ---------------------------------------------------------------------------
# Asset list resolution
# ---------------------------------------------------------------------------

resolve_tag() {
    local raw="$1"
    if [[ "$raw" == "latest" ]]; then
        if command -v gh >/dev/null 2>&1; then
            gh release view --repo "$REPO" --json tagName -q .tagName
        else
            curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
                | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1
        fi
    else
        echo "$raw"
    fi
}

TAG="$(resolve_tag "$TAG")"
info "Repo: $REPO"
info "Tag : $TAG"

ASSET_BASE_URL="https://github.com/$REPO/releases/download/$TAG"

assets_for_filter() {
    case "$FILTER" in
        linux)   echo "KatanA-linux-x86_64.tar.gz" ;;
        windows) echo "KatanA-windows-x86_64.zip KatanA-windows-x86_64.msi" ;;
        macos)   echo "KatanA-macOS.zip" ;;
        all)
            echo "KatanA-linux-x86_64.tar.gz KatanA-windows-x86_64.zip KatanA-windows-x86_64.msi KatanA-macOS.zip"
            ;;
        *)
            fail "Unknown filter: $FILTER"
            exit 1
            ;;
    esac
}

# ---------------------------------------------------------------------------
# Download helpers
# ---------------------------------------------------------------------------

download() {
    local name="$1"
    local url="$ASSET_BASE_URL/$name"
    if [[ -n "${KATANA_RELEASE_ASSET_DIR:-}" ]]; then
        local source_path="$KATANA_RELEASE_ASSET_DIR/$name"
        if [[ ! -f "$source_path" ]]; then
            fail "Local asset not found: $source_path"
            return 1
        fi
        cp "$source_path" "$name"
        ok "Loaded local $name ($(du -h "$name" | awk '{print $1}'))"
        return
    fi
    info "Downloading $name ..."
    if ! curl -fsSL --retry 2 -o "$name" "$url"; then
        fail "Could not download $name"
        return 1
    fi
    ok "Downloaded $name ($(du -h "$name" | awk '{print $1}'))"
}

sha256_of() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        sha256sum "$1" | awk '{print $1}'
    fi
}

# ---------------------------------------------------------------------------
