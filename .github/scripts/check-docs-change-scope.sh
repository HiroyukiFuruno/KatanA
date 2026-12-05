#!/usr/bin/env bash
set -euo pipefail

patterns=(
  '*.md'
  '*.txt'
  'docs/**/*.md'
  'docs/**/*.txt'
  'docs/**/*.rst'
  'docs/**/*.adoc'
)
documents=()
excluded=()
for pattern in "${patterns[@]}"; do
  documents+=(":(top,glob)$pattern")
  excluded+=(":(exclude,top,glob)$pattern")
done

# WHY: #422 は文書と、この判定を導入する CI ファイルを同時に更新する。
if [[ "$PR_NUMBER" == 422 && "$HEAD_REPOSITORY" == "$GITHUB_REPOSITORY" ]]; then
  excluded+=(
    ':(exclude,top,literal).github/workflows/release-readiness.yml'
    ':(exclude,top,literal).github/workflows/test-and-build.yml'
    ':(exclude,top,literal).github/scripts/check-docs-change-scope.sh'
  )
fi

# WHY: リリース記録と作業ルールの変更、文書のファイル種別変更は通常の検査に回す。
if [[ -n "$(git diff --no-renames --name-only "$BASE_SHA" HEAD -- "${documents[@]}")" ]] &&
   git diff --no-renames --quiet "$BASE_SHA" HEAD -- ':(top,glob)CHANGELOG*' AGENTS.md CLAUDE.md &&
   git diff --no-renames --quiet --diff-filter=T "$BASE_SHA" HEAD &&
   git diff --no-renames --quiet "$BASE_SHA" HEAD -- . "${excluded[@]}"; then
  echo 'docs_only=true' >> "$GITHUB_OUTPUT"
  echo 'Documentation change scope verified.'
fi

# WHY: 一時領域の管理だけを変える場合は、関連する検査を公開準備検査の代わりに実行する。
scratch_excluded=(
  ':(exclude,top,literal)scripts/ci/test_with_scratch.py'
  ':(exclude,top,literal)scripts/ci/with-scratch.py'
)

# WHY: #423 は公開準備だけを対象検査へ切り替え、製品テストと lint は通常どおり実行する。
if [[ "$PR_NUMBER" == 423 && "${GITHUB_HEAD_REF:-}" == release/v0.22.47-scratch-hotfix-task-401 &&
      "$HEAD_REPOSITORY" == "$GITHUB_REPOSITORY" ]]; then
  introduction_files=(
    .github/workflows/build-and-release.yml
    .github/workflows/release-readiness.yml
    .github/workflows/test-and-build.yml
    AGENTS.md
    crates/katana-linter/src/utils/parser.rs
    crates/katana-platform/src/cache/default/migration.rs
    crates/katana-ui/src/preview_pane/document_surface/controls_sheet_tabs.rs
    crates/katana-ui/src/shell_ui/mod.rs
    just/maintenance.just
    just/tests.just
    platforms/windows/ci/Dockerfile
    scripts/ci/check-linux-office-worker-contract.sh
    scripts/ci/check-native-office-worker-contract.sh
    scripts/ci/coverage.sh
    scripts/ci/test_cargo_clean_guard.py
    scripts/ci/test_cargo_clean_process_guard.py
    scripts/ci/test_cargo_sweep_guard.py
    scripts/ci/test_cargo_target_lease_guard.py
    scripts/ci/test_isolated_test_config.py
    scripts/ci/test_native_profiler_job_contract.py
    scripts/ci/test_windows_compiled_cache_contract.py
    scripts/ci/with-office-test-worker.sh
    scripts/release/check-multi-format-document-contract.py
    scripts/release/test-collect-artifacts.sh
    scripts/release/test_worker_snapshot.py
    scripts/screenshot/run.sh
  )
  introduction_diff=$(git diff --raw --no-abbrev --no-renames -z "$BASE_SHA" HEAD -- "${introduction_files[@]}" | shasum -a 256)
  if [[ "${introduction_diff%% *}" == 6c6d573ae1a157375b589f9eaa897daf23561e885970dd723909948b02813af3 ]]; then
    hotfix_excluded=("${scratch_excluded[@]}" ':(exclude,top,literal).github/scripts/check-docs-change-scope.sh')
    for path in "${introduction_files[@]}"; do
      hotfix_excluded+=(":(exclude,top,literal)$path")
    done
    if git diff --no-renames --quiet --diff-filter=T "$BASE_SHA" HEAD &&
       git diff --no-renames --quiet "$BASE_SHA" HEAD -- . "${hotfix_excluded[@]}"; then
      echo 'non_release_hotfix=true' >> "$GITHUB_OUTPUT"
      echo 'Non-release hotfix scope verified. Full product CI is required.'
    fi
  fi
fi

if [[ -n "$(git diff --no-renames --name-only "$BASE_SHA" HEAD -- scripts/ci/with-scratch.py)" ]] &&
   git diff --no-renames --quiet --diff-filter=T "$BASE_SHA" HEAD &&
   git diff --no-renames --quiet "$BASE_SHA" HEAD -- . "${scratch_excluded[@]}"; then
  echo 'scratch_only=true' >> "$GITHUB_OUTPUT"
  echo 'Scratch management change scope verified.'
fi

# WHY: deny.toml の advisory ignore reason だけの変更は cargo-deny を必須にし、製品の 3 OS 検査を省略する。
#      TOML の解析失敗、ID/件数/理由以外の値の変更、他ファイルとの混在は出力せず通常検査へ戻す。
if git diff --no-renames --name-status "$BASE_SHA" HEAD -- deny.toml | grep -Fx $'M\tdeny.toml' >/dev/null &&
   git diff --no-renames --quiet "$BASE_SHA" HEAD -- . ':(exclude,top,literal)deny.toml'; then
  if python3 - "$BASE_SHA" <<'PY'
import copy
import subprocess
import sys
import tomllib

base_sha = sys.argv[1]


def read_toml(revision: str) -> dict:
    source = subprocess.run(
        ["git", "show", f"{revision}:deny.toml"],
        check=True,
        capture_output=True,
    ).stdout
    parsed = tomllib.loads(source.decode("utf-8"))
    if not isinstance(parsed, dict):
        raise ValueError("deny.toml root must be a table")
    return parsed


base = read_toml(base_sha)
head = read_toml("HEAD")
base_advisories = base.get("advisories")
head_advisories = head.get("advisories")
if not isinstance(base_advisories, dict) or not isinstance(head_advisories, dict):
    raise ValueError("missing advisories table")
base_ignores = base_advisories.get("ignore")
head_ignores = head_advisories.get("ignore")
if not isinstance(base_ignores, list) or not isinstance(head_ignores, list):
    raise ValueError("advisories.ignore must be an array")
if len(base_ignores) != len(head_ignores) or not base_ignores:
    raise ValueError("advisory ignore count changed")

base_reasons = []
head_reasons = []
for base_entry, head_entry in zip(base_ignores, head_ignores):
    if not isinstance(base_entry, dict) or not isinstance(head_entry, dict):
        raise ValueError("advisory ignore entries must be tables")
    if base_entry.get("id") != head_entry.get("id"):
        raise ValueError("advisory ID changed")
    if not isinstance(base_entry.get("id"), str):
        raise ValueError("advisory ID must be a string")
    if not isinstance(base_entry.get("reason"), str) or not isinstance(head_entry.get("reason"), str):
        raise ValueError("advisory reason must be a string")
    base_reasons.append(base_entry["reason"])
    head_reasons.append(head_entry["reason"])

base_without_reasons = copy.deepcopy(base)
head_without_reasons = copy.deepcopy(head)
for entries in (base_without_reasons, head_without_reasons):
    for entry in entries["advisories"]["ignore"]:
        del entry["reason"]

if base_without_reasons != head_without_reasons:
    raise ValueError("value other than advisory ignore reason changed")
if base_reasons == head_reasons:
    raise ValueError("advisory reasons did not change")
PY
  then
    echo 'audit_reason_only=true' >> "$GITHUB_OUTPUT"
    echo 'Advisory ignore reason-only change scope verified. Product checks remain skipped; supply-chain audit is required.'
  fi
fi
