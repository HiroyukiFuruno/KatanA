#!/usr/bin/env bash
set -euo pipefail

branch=${1-}
target_version=${2-}
requested_mode=${3-}

# WHY: v0.22.47のcontroller修復だけは公開元と検証条件をgate本体で確認する。
if [[ "$requested_mode" == "postpublication-controller-repair" ]]; then
    printf '%s\n' 'controller repair mode cannot be requested directly' >&2
    exit 2
fi

if [[ "$branch" == "release/v0.22.47-postpublication-controller" &&
      "$target_version" == "0.22.47" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'postpublication-controller-repair'
# WHY: 公開後の自動検証へ切り替える対象を完全一致に限定し、他経路のstrict条件を保持する。
elif [[ "$branch" == "release/v0.22.42-public-release-evidence" &&
      "$target_version" == "0.22.42" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-automated'
elif [[ "$branch" == "release/v0.22.43-public-release-evidence" &&
      "$target_version" == "0.22.43" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.44-public-release-evidence" &&
      "$target_version" == "0.22.44" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.45-public-release-evidence" &&
      "$target_version" == "0.22.45" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.52-public-release-evidence" &&
      "$target_version" == "0.22.52" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" || "$requested_mode" == "post-release-evidence" ) ]]; then
    if [[ -e openspec/changes/v0-22-52-release-backlog ]]; then
        echo "v0.22.52 evidence requires the completed archive" >&2
        exit 2
    fi
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.51-public-release-evidence" &&
      "$target_version" == "0.22.51" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" || "$requested_mode" == "post-release-evidence" ) ]]; then
    if [[ -e openspec/changes/v0-22-51-dependency-refresh ]]; then
        echo "v0.22.51 evidence requires the completed archive" >&2
        exit 2
    fi
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.47-public-release-evidence" &&
      "$target_version" == "0.22.47" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-evidence'
elif [[ "$branch" == "release/v0.22.46-public-release-evidence" &&
      "$target_version" == "0.22.46" &&
      ( -z "$requested_mode" || "$requested_mode" == "pr-bootstrap" ) ]]; then
    printf '%s\n' 'post-release-evidence'
else
    printf '%s\n' "$requested_mode"
fi

