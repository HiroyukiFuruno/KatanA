#!/bin/zsh
# =============================================================================
# KatanA — Linuxbrew Formula Updater
# =============================================================================
# Usage: ./scripts/release/update-linuxbrew.sh <VERSION> <SHA256> <TAR_NAME> [--version-only|--print-versioned|--print-latest]
# =============================================================================

set -euo pipefail

VERSION=$1
SHA256=$2
TAR_NAME=$3
VERSION_ONLY=0

if [[ "${4:-}" == "--version-only" ]]; then
    VERSION_ONLY=1
fi

if [[ -z "$VERSION" || -z "$SHA256" || -z "$TAR_NAME" ]]; then
    echo "Usage: $0 <VERSION> <SHA256> <TAR_NAME> [--version-only|--print-versioned|--print-latest]" >&2
    exit 1
fi

VERSION_NUM="${VERSION#v}"

# Token Selection
TOKEN="${HOMEBREW_KATANA_GIT_TOKEN:-${GITHUB_TOKEN:-}}"
if [[ "${4:-}" != --print-latest && "${4:-}" != --print-versioned && -z "$TOKEN" ]]; then
    echo "Error: Homebrew update token is not set." >&2
    exit 1
fi

REPO="yukiyukiyukihiro/homebrew-katana"

# Convert formula name to class name
# katana-desktop@0.18.1 -> KatanaDesktopAT0181
# katana-desktop -> KatanaDesktop
function get_class_name() {
    local TOKEN=$1
    # Replace - with space, capitalize words, remove spaces, replace @ with AT, remove .
    echo "$TOKEN" | sed 's/-/ /g' | awk '{for(i=1;i<=NF;i++)sub(/./,toupper(substr($i,1,1)),$i);print}' | sed 's/ //g' | sed 's/@/AT/g' | sed 's/\.//g'
}

function upload_formula() {
    local PATH_FI=$1
    local FORMULA_NAME=$2
    local CLASS_NAME=$3

    echo "[INFO] Preparing Formula content for $FORMULA_NAME (Class: $CLASS_NAME)..." >&2

    local FORMULA_CONTENT=""
    FORMULA_CONTENT+="class ${CLASS_NAME} < Formula\n"
    FORMULA_CONTENT+="  desc \"Markdown viewer with live preview and Mermaid diagrams\"\n"
    FORMULA_CONTENT+="  homepage \"https://github.com/yukiyukiyukihiro/KatanA\"\n"
    FORMULA_CONTENT+="  url \"https://github.com/yukiyukiyukihiro/KatanA/releases/download/${VERSION}/${TAR_NAME}\"\n"
    FORMULA_CONTENT+="  version \"${VERSION_NUM}\"\n"
    FORMULA_CONTENT+="  sha256 \"${SHA256}\"\n\n"
    FORMULA_CONTENT+="  depends_on :linux\n\n"
    FORMULA_CONTENT+="  link_overwrite \"bin/katana-desktop\"\n\n"
    FORMULA_CONTENT+="  def install\n"
    FORMULA_CONTENT+="    bin.install \"KatanA\" => \"katana-desktop\"\n"
    FORMULA_CONTENT+="    bin.install \"kdv-office-worker\"\n"
    FORMULA_CONTENT+="  end\n"
    FORMULA_CONTENT+="\n  test do\n"
    FORMULA_CONTENT+="    assert_path_exists bin/\"katana-desktop\"\n"
    FORMULA_CONTENT+="    output = shell_output(\"#{bin}/kdv-office-worker 2>&1\", 64)\n"
    FORMULA_CONTENT+="    assert_match \"KDV office worker usage error: workspace argument is missing\", output\n"
    FORMULA_CONTENT+="  end\n"
    FORMULA_CONTENT+="end\n"

    if [[ "${4:-}" == --print ]]; then
        printf "%b" "$FORMULA_CONTENT"
        return
    fi

    local ENCODED=$(printf "%b" "$FORMULA_CONTENT" | base64 | tr -d '\n')
    
    echo "[INFO] Fetching current Formula at $PATH_FI from $REPO..."
    local CURRENT=$(curl -s -H "Authorization: token $TOKEN" "https://api.github.com/repos/$REPO/contents/$PATH_FI")
    
    local FILE_SHA=""
    if printf "%s" "$CURRENT" | python3 -c "import sys,json; d=json.load(sys.stdin); sys.exit(0 if 'sha' in d else 1)" 2>/dev/null; then
        FILE_SHA=$(printf "%s" "$CURRENT" | python3 -c "import sys,json; print(json.load(sys.stdin)['sha'])")
    fi

    local JSON_PAYLOAD=""
    if [[ -n "$FILE_SHA" ]]; then
        JSON_PAYLOAD="{\"message\": \"chore: update $FORMULA_NAME to $VERSION_NUM\", \"content\": \"$ENCODED\", \"sha\": \"$FILE_SHA\"}"
    else
        JSON_PAYLOAD="{\"message\": \"chore: add $FORMULA_NAME ($VERSION_NUM)\", \"content\": \"$ENCODED\"}"
    fi

    echo "[INFO] Updating Formula in $REPO..."
    local RESPONSE=$(curl -s -w "\n%{http_code}" -X PUT \
      -H "Authorization: token $TOKEN" \
      -H "Content-Type: application/json" \
      "https://api.github.com/repos/$REPO/contents/$PATH_FI" \
      -d "$JSON_PAYLOAD")

    local HTTP_CODE=$(echo "$RESPONSE" | tail -1)
    local BODY=$(echo "$RESPONSE" | sed '$d')

    if [[ "$HTTP_CODE" -ge 200 && "$HTTP_CODE" -lt 300 ]]; then
        local URL=$(echo "$BODY" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('content',{}).get('html_url','unknown'))")
        echo "[OK] Updated Homebrew Formula: $URL"
    else
        echo "Error: Failed to update Formula $FORMULA_NAME (HTTP $HTTP_CODE)." >&2
        echo "$BODY" >&2
        exit 1
    fi
}

# Always create the version-specific formula:
CLASS_VERSIONED=$(get_class_name "katana-desktop@${VERSION_NUM}")
case "${4:-}" in
    --print-versioned)
        upload_formula "" "katana-desktop@${VERSION_NUM}" "$CLASS_VERSIONED" --print
        exit 0 ;;
    --print-latest)
        upload_formula "" "katana-desktop" "KatanaDesktop" --print
        exit 0 ;;
    ""|--version-only) ;;
    *) echo "Unknown option: $4" >&2; exit 1 ;;
esac
upload_formula "Formula/katana-desktop@${VERSION_NUM}.rb" "katana-desktop@${VERSION_NUM}" "$CLASS_VERSIONED"

# If not --version-only, also update the main latest formula:
if [[ "$VERSION_ONLY" == "0" ]]; then
    upload_formula "Formula/katana-desktop.rb" "katana-desktop" "KatanaDesktop"
fi
