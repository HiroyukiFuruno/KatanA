#!/bin/zsh
set -euo pipefail

source "$(dirname "$0")/resolve-readiness-target.sh"

# 5. Version increment or published-release guard
CONTROLLER_REPAIR_MODE=false
if [[ "$TASK_GATE_MODE" == "postpublication-controller-repair" ]]; then
    CONTROLLER_REPAIR_MODE=true
fi
if [[ "$TARGET_VERSION" == "0.22.47" &&
      ( "$TASK_GATE_MODE" == "post-release-host" || "$TASK_GATE_MODE" == "post-release-automated" ||
        ( "$TASK_GATE_MODE" == "post-release-evidence" &&
          "$CURRENT_BRANCH" != "release/v0.22.47-public-release-evidence" ) ) ]]; then
    error "v0.22.47 post-release evidence requires the exact records branch."
    exit 1
fi
if [[ "$TARGET_VERSION" == "0.22.46" &&
      ( "$TASK_GATE_MODE" == "post-release-host" || "$TASK_GATE_MODE" == "post-release-automated" ||
        ( "$TASK_GATE_MODE" == "post-release-evidence" &&
          "$CURRENT_BRANCH" != "release/v0.22.46-public-release-evidence" ) ) ]]; then
    error "v0.22.46 post-release evidence requires the exact records branch."
    exit 1
fi
if [[ "$RELEASE_CONTROL_ONLY_REQUESTED" == "true" ]]; then
    if [[ "${GITHUB_ACTIONS:-false}" != "true" || "${GITHUB_EVENT_NAME:-}" != "pull_request" ||
          -z "${RELEASE_BASE_SHA:-}" || -z "${RELEASE_HEAD_SHA:-}" ||
          -z "${GITHUB_EVENT_PATH:-}" || ! -r "${GITHUB_EVENT_PATH:-/nonexistent}" ]]; then
        error "Release-control-only mode requires a pull_request CI base/head SHA."
        exit 1
    fi
    EVENT_SHAS=$(python3 - "$GITHUB_EVENT_PATH" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as handle:
    event = json.load(handle)
pull_request = event["pull_request"]
print(pull_request["base"]["sha"])
print(pull_request["head"]["sha"])
PY
    ) || {
        error "Could not read pull_request base/head SHA from GITHUB_EVENT_PATH."
        exit 1
    }
    EVENT_BASE_SHA=${EVENT_SHAS%%$'\n'*}
    EVENT_HEAD_SHA=${EVENT_SHAS#*$'\n'}
    if [[ "$RELEASE_BASE_SHA" != "$EVENT_BASE_SHA" || "$RELEASE_HEAD_SHA" != "$EVENT_HEAD_SHA" ]]; then
        error "Release-control-only SHA inputs do not match the pull_request event."
        exit 1
    fi
    RELEASE_SCOPE=$(python3 -B scripts/release/classify-release-change.py \
        --base "$RELEASE_BASE_SHA" --head "$RELEASE_HEAD_SHA" 2>/dev/null) || {
        error "Could not verify release-control-only change scope."
        exit 1
    }
    if [[ "$RELEASE_SCOPE" != "release_control_only=true" ]]; then
        error "Release-control-only mode was not proven by the base/head diff."
        exit 1
    fi
    RELEASE_REPO=${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}
    RELEASE_STATE=$(gh release view \
        --repo "$RELEASE_REPO" \
        --json tagName,isDraft,isPrerelease \
        --jq '.tagName + " draft=" + (.isDraft | tostring) + " prerelease=" + (.isPrerelease | tostring)' 2>/dev/null) || {
        error "Published stable GitHub Release v${TARGET_VERSION} is required for release-control-only changes."
        exit 1
    }
    LATEST_RELEASE_TAG=${RELEASE_STATE%% draft=*}
    if [[ ! "$RELEASE_STATE" =~ ^v[0-9]+\.[0-9]+\.[0-9]+\ draft=(true|false)\ prerelease=(true|false)$ ||
          "$RELEASE_STATE" == *" draft=true "* || "$RELEASE_STATE" == *" prerelease=true" ]]; then
        error "Latest GitHub Release is not a published stable release: ${RELEASE_STATE}"
        exit 1
    fi
    if [[ "$RELEASE_STATE" != "v${TARGET_VERSION} draft=false prerelease=false" ]]; then
        if ! ./scripts/release/check-version-increment.sh "$TARGET_VERSION" CHANGELOG.md "${LATEST_RELEASE_TAG#v}"; then
            error "Release-control-only target v${TARGET_VERSION} failed the existing version increment check against ${LATEST_RELEASE_TAG}."
            exit 1
        fi
        success "Release-control-only target v${TARGET_VERSION} passed the existing version increment check after ${LATEST_RELEASE_TAG}."
    else
        success "Release-control-only change matches the published stable release v${TARGET_VERSION}."
    fi
elif [[ "$MAINTENANCE_REQUESTED" == "true" ]]; then
    if [[ "${GITHUB_ACTIONS:-}" != "true" || "${GITHUB_EVENT_NAME:-}" != "pull_request" ]]; then
        error "Maintenance readiness requires a GitHub pull_request event."
        exit 1
    fi
    python3 -B scripts/release/check-maintenance-scope.py
    PUBLISHED_STATE=$(gh release view --repo "$GITHUB_REPOSITORY" \
        --json tagName,isDraft,isPrerelease \
        --jq '.tagName + " draft=" + (.isDraft | tostring) + " prerelease=" + (.isPrerelease | tostring)')
    if [[ "$PUBLISHED_STATE" != "v${TARGET_VERSION} draft=false prerelease=false" ]]; then
        error "Maintenance requires the same version as the latest stable release."
        exit 1
    fi
    success "Maintenance preserves published version v${TARGET_VERSION} without scheduling a release."
    if [[ "$TARGET_VERSION" == "0.22.52" && ! -e openspec/changes/v0-22-52-release-backlog ]]; then
        export KATANA_ARCHIVED_MAINTENANCE=true
        TASK_GATE_MODE=post-release-evidence
    fi
elif [[ "$TASK_GATE_MODE" == "post-release-evidence" || "$TASK_GATE_MODE" == "post-release-host" || "$TASK_GATE_MODE" == "post-release-automated" ]]; then
    RELEASE_STATE=$(gh release view "v${TARGET_VERSION}" \
        --repo "${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}" \
        --json tagName,isDraft,isPrerelease \
        --jq '.tagName + " draft=" + (.isDraft | tostring) + " prerelease=" + (.isPrerelease | tostring)' 2>/dev/null) || {
        error "Published GitHub Release v${TARGET_VERSION} is required for post-release evidence."
        exit 1
    }
    if [[ "$RELEASE_STATE" != "v${TARGET_VERSION} draft=false prerelease=false" ]]; then
        error "v${TARGET_VERSION} is not a published stable GitHub Release: ${RELEASE_STATE}"
        exit 1
    fi
    success "Published stable GitHub Release v${TARGET_VERSION} is present."
elif [[ "$CONTROLLER_REPAIR_MODE" == "true" ]]; then
    RELEASE_REPO=${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}
    if [[ "$RELEASE_REPO" != "yukiyukiyukihiro/KatanA" ]]; then
        error "v0.22.47 controller repair is restricted to yukiyukiyukihiro/KatanA."
        exit 1
    fi
    RELEASE_STATE=$(gh release view "v${TARGET_VERSION}" \
        --repo "$RELEASE_REPO" \
        --json tagName,isDraft,isPrerelease \
        --jq '.tagName + " draft=" + (.isDraft | tostring) + " prerelease=" + (.isPrerelease | tostring)' 2>/dev/null) || {
        error "Published GitHub Release v${TARGET_VERSION} is required for controller repair."
        exit 1
    }
    if [[ "$RELEASE_STATE" != "v${TARGET_VERSION} draft=false prerelease=false" ]]; then
        error "v${TARGET_VERSION} is not a published stable GitHub Release: ${RELEASE_STATE}"
        exit 1
    fi
    success "Published stable GitHub Release v${TARGET_VERSION} is present."
    PUBLISHED=$(gh api "repos/${RELEASE_REPO}/commits/v0.22.47" --jq '.sha' 2>/dev/null) || {
        error "Could not resolve the published v0.22.47 commit source."
        exit 1
    }
    if [[ "$PUBLISHED" != "6dabe8531e2b340630887967b63206b59ebc6de3" ]]; then
        error "Published v0.22.47 source differs from the approved product source."
        exit 1
    fi
    python3 -B -c 'import sys; from pathlib import Path; sys.path.insert(0, str(Path.cwd() / "scripts/release")); from postpublication_controller_scope import verify_host_controller; verify_host_controller(Path.cwd(), "6dabe8531e2b340630887967b63206b59ebc6de3", controller=None)' || {
        error "Committed host controller is outside the approved post-publication scope."
        exit 1
    }
    success "Published source and committed controller scope are verified."
else
    if ! ./scripts/release/check-version-increment.sh "$TARGET_VERSION"; then
        error "Version increment check failed for v${TARGET_VERSION}."
        exit 1
    fi
fi

# WHY: v43の公開後記録だけを公開sourceと実在するtaskfileへ結び付ける。
if [[ "$CURRENT_BRANCH" == "release/v0.22.43-public-release-evidence" &&
      "$TARGET_VERSION" == "0.22.43" && "$TASK_GATE_MODE" == "post-release-evidence" ]]; then
    python3 -B scripts/release/check-v043-postpublication-scope.py \
        --root "$PWD" --branch "$CURRENT_BRANCH" --version "$TARGET_VERSION" \
        --repository "${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}"
fi

# WHY: v44も公開sourceに固定し、製品を変更しない記録と整理だけを許可する。
if [[ "$CURRENT_BRANCH" == "release/v0.22.44-public-release-evidence" &&
      "$TARGET_VERSION" == "0.22.44" && "$TASK_GATE_MODE" == "post-release-evidence" ]]; then
    python3 -B scripts/release/check-v043-postpublication-scope.py \
        --root "$PWD" --branch "$CURRENT_BRANCH" --version "$TARGET_VERSION" \
        --repository "${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}"
fi

# WHY: 指定版の公開後記録を実tag/run/公開identity証跡へ結合し、製品sourceを変更させない。
if [[ ( "$CURRENT_BRANCH" == "release/v0.22.47-public-release-evidence" && "$TARGET_VERSION" == "0.22.47" ) ||
      ( "$CURRENT_BRANCH" == "release/v0.22.45-public-release-evidence" && "$TARGET_VERSION" == "0.22.45" ) ||
      ( "$CURRENT_BRANCH" == "release/v0.22.46-public-release-evidence" && "$TARGET_VERSION" == "0.22.46" ) ]] &&
      [[ "$TASK_GATE_MODE" == "post-release-evidence" ]]; then
    RECORDS_PYTHON=python3
    if [[ "$TARGET_VERSION" == "0.22.47" ]]; then
        bash scripts/release/prepare-evidence-python.sh
        RECORDS_PYTHON=tmp/release-evidence-python/bin/python
    fi
    "$RECORDS_PYTHON" -B scripts/release/future_publication_records.py \
        --root "$PWD" --branch "$CURRENT_BRANCH" --version "$TARGET_VERSION" \
        --repository "${KATANA_RELEASE_REPO:-yukiyukiyukihiro/KatanA}"
fi

# 6. Branch naming vs Target Version for Release branches
validate_readiness_branch

# 7. Run preflight
if [[ "$CONTROLLER_REPAIR_MODE" == "true" ]]; then
    # Controller修復PRはOpenSpecの既存bootstrap相で検査し、native完了を要求しない。
    if ! KATANA_OPENSPEC_TASK_GATE="pr-bootstrap" ./scripts/release/preflight.sh "$TARGET_VERSION"; then
        error "Preflight checks failed for v${TARGET_VERSION}."
        exit 1
    fi
else
    if ! KATANA_OPENSPEC_TASK_GATE="$TASK_GATE_MODE" ./scripts/release/preflight.sh "$TARGET_VERSION"; then
        error "Preflight checks failed for v${TARGET_VERSION}."
        exit 1
    fi
fi

success "Mechanical pre-PR checks passed."
