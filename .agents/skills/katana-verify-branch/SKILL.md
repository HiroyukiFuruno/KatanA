---
name: katana-verify-branch
description: Reproduce and verify KatanA release verification branches, selected CI tests, and their handoff into the release integration gate.
---

# KatanA verify branch

Use this skill when a KatanA task needs a reproducible `release/ci-*` verification branch or when a targeted result must be distinguished from the full release integration gate.

## Source of truth

Before running or documenting a command, inspect the current checkout and these files; do not copy a historical run or assume a branch is current:

- `.github/workflows/test-and-build.yml`
- `lefthook.yml`
- `scripts/release/verify-version-bump-ci.sh`
- `.github/workflows/build-and-release.yml`

Record the exact commit SHA, branch, runner, package, full test name, optional integration target, and whether the Office worker was enabled.

## Reproduce one selected test

1. Create `release/ci-<short-purpose>` from the release branch commit under test; this prefix is part of the workflow admission condition.
2. Determine the full test name and its package from the source. Run only local checks needed for the change; use CI for other OS cases.
3. Dispatch **CI** (`.github/workflows/test-and-build.yml`) on the verification branch with `os`, `package`, `test`, and, when applicable, `integration_target` and `office_worker=true`. The `selected-case` job runs only when the event is `workflow_dispatch`, the ref starts with `release/ci-`, and `inputs.test` is non-empty.
4. The job checks package/test/target character constraints, requires the exact `<full_test_name>: test` listing, then runs the same locked exact test with `--include-ignored --nocapture`. A successful dispatch is evidence for that selected case only; it is not the three-OS product gate.

Do not use an empty `test`, an unlisted test name, a missing integration target, or a successful workflow with no selected-case job as proof. A zero-case/empty result is an admission failure, not a passing verification.

## Local hook boundary

On `release/ci-*`, `lefthook` skips `pr-ready-check` and `check-strict`; its pre-push verification is only:

```bash
git diff --check origin/master...HEAD
```

Therefore a clean push hook on a verification branch does not replace review, required checks, or release preflight. Keep this branch for targeted reproduction and evidence, not as the release integration branch.

## Release integration handoff

Verify the successful run's head SHA equals the intended verification commit, then integrate that commit into `release/vX.Y.Z` using a fast-forward merge when possible. Confirm the release branch contains the tested commit. Create a PR if the integration requires review or non-fast-forward resolution. Merge the release branch into `master` through the repository PR process. Keep the targeted result attached as evidence, then complete the normal Draft review/triage/reply-resolve/Ready sequence and verify the current required checks on the current commit. Do not promote a selected-case run to a full CI result.

The release workflow's primary trigger is a merged `release/vX.Y.Z` PR into `master`. Its preflight verifies the version-bump CI gate against the merge commit using `scripts/release/verify-version-bump-ci.sh`; when the version files changed, the matching `test-and-build.yml` run must be completed successfully for the same full SHA and is rechecked against the current `master` before the receipt is accepted. If the version files did not change, that script explicitly reports that a version CI wait is not required; this is not permission to skip the other required release checks.

## Evidence and stopping rules

Preserve the workflow URL/run ID, attempt, commit SHA, selected inputs, exact test-list output, and final conclusion. Distinguish these states:

- selected-case success: one targeted test passed;
- full CI success: the required workflow jobs for the release integration commit passed;
- release publication: the merged release branch triggered the release workflow and its publication checks passed.

If any state is missing, report it as incomplete and continue independent checks that are in scope. Do not claim release readiness from a local hook, a zero selected-case count, an old run, or a different commit.
