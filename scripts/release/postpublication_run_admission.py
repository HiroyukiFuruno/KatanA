"""Admit only successful product and publication jobs for a published source."""

from __future__ import annotations

import argparse
import base64
import json
import subprocess
import sys
from pathlib import Path
from manual_bump_artifact import download_artifact
from manual_bump_artifact import manual_steps_succeeded
from manual_bump_artifact import validate_artifact
from manual_bump_artifact import validate_commit_metadata
from manual_bump_transition import git as transition_git
from manual_bump_transition import REVIEWED_SCHEMA, verify_transition
from postpublication_source_binding import REPOSITORY
from postpublication_source_binding import WORKFLOW
from postpublication_source_binding import SourceBinding
from postpublication_source_binding import bind_workflow_run
from postpublication_source_binding import validate_version
from postpublication_source_binding import verify_tag_source
from publication_candidates import (
    _api_json, _api_object, _candidate_runs, _direct_candidates, _is_release_pull_request,
    _newest_candidate, _pages, _pull_request_candidates, _pull_request_numbers,
    _run_sort_key, _verified_pull_request,
)
from publication_jobs import (
    API_TIMEOUT_SECONDS, FULL_COMMIT_PATTERN, OPTIONAL_JOBS, REQUIRED_JOBS,
    TERMINAL_JOB_CONCLUSIONS, _collect_named_jobs, _flatten_job_pages,
    _optional_job_results, _positive, _validate_job_identity, _validate_required_jobs,
    _validate_run_metadata, verify_run,
)


def _source_binding_record(binding: SourceBinding) -> dict:
    return {
        "kind": binding.kind,
        "product_commit": binding.product_commit,
        "tag": binding.tag,
        "run_head_sha": binding.run_head_sha,
        "head_branch": binding.head_branch,
        "event": binding.event,
        "pull_request_number": binding.pull_request_number,
        "merged_at": binding.merged_at.isoformat() if binding.merged_at else None,
    }


def _write_new_output(output: Path, admitted: dict) -> None:
    serialized = json.dumps(admitted, ensure_ascii=False, indent=2) + "\n"
    # 出力証跡を既存ファイルやリンクで上書きしない。
    with output.open("x", encoding="utf-8") as stream:
        stream.write(serialized)


def bind_generated_transition(root: Path, run: dict, artifact: dict, archive: bytes,
                              trigger: str, source: str, version: str) -> tuple[SourceBinding, dict]:
    bind_workflow_run(run, trigger, version)
    trusted = (WORKFLOW, "scripts/release/bump-version.sh", "scripts/release/manual_bump_transition.py",
               "scripts/release/manual_bump_graphql.py")
    if transition_git(root, "ls-tree", trigger, "--", "scripts/screenshot/Cargo.lock"):
        trusted += ("scripts/release/reviewed_version_files.py", f"scripts/release/notes/{version}.en.md",
                    f"scripts/release/notes/{version}.ja.md")
    for path in trusted:
        transition_git(root, "cat-file", "-e", f"{trigger}:{path}")
        transition_git(root, "cat-file", "-e", f"HEAD:{path}")
    if transition_git(root, "diff", "--name-only", "-z", trigger, "HEAD", "--", *trusted):
        raise ValueError("manual transition producer differs from the trusted controller")
    record, raw = validate_artifact(artifact, run, archive)
    commits = verify_transition(root, record, trigger, source, version, run["id"], run["run_attempt"])
    binding = SourceBinding("generated_manual_bump", source, version, trigger, "master", "workflow_dispatch")
    return binding, {"artifact": artifact, "transition": record,
                     "transition_raw_base64": base64.b64encode(raw).decode("ascii"), "commits": commits}


def _generated_candidates(root: Path, source: str, version: str) -> list[tuple[dict, SourceBinding, dict]]:
    result = []
    for distance in (1, 2, 3):
        result.extend(_generated_candidates_at_distance(root, source, version, distance))
    return result


def _generated_candidates_at_distance(root: Path, source: str, version: str,
                                      distance: int) -> list[tuple[dict, SourceBinding, dict]]:
    try:
        trigger = transition_git(root, "rev-parse", "--verify", f"{source}~{distance}").decode().strip()
    except subprocess.CalledProcessError:
        return []
    pages = _pages(_api_json(
        f"repos/{REPOSITORY}/actions/workflows/build-and-release.yml/runs?head_sha={trigger}&per_page=100"
    ))
    result = []
    for run in _candidate_runs(pages, trigger):
        if run.get("event") != "workflow_dispatch" or run.get("head_branch") != "master":
            continue
        bind_workflow_run(run, trigger, version)
        artifact_pages = _pages(_api_json(f"repos/{REPOSITORY}/actions/runs/{run['id']}/artifacts?per_page=100"))
        artifacts = [artifact for page in artifact_pages for artifact in page.get("artifacts", [])
                     if artifact.get("name") == f"manual-bump-transition-{run['run_attempt']}"]
        if not artifacts:
            continue
        if len(artifacts) != 1:
            raise ValueError("duplicate manual transition artifacts")
        artifact = artifacts[0]
        archive = download_artifact(artifact)
        advertised, _ = validate_artifact(artifact, run, archive)
        if advertised.get("source") != source or advertised.get("version") != version:
            continue
        binding, evidence = bind_generated_transition(root, run, artifact, archive, trigger, source, version)
        result.append((run, binding, evidence))
    return result


def admit(source: str, version: str, output: Path, root: Path | None = None) -> tuple[int, int, str]:
    if not isinstance(output, Path):
        raise ValueError("output path must be a Path")
    if not isinstance(source, str) or not FULL_COMMIT_PATTERN.fullmatch(source):
        raise ValueError("full source commit is invalid")
    version = validate_version(version)
    verify_tag_source(_api_object(f"repos/{REPOSITORY}/commits/{version}"), source)
    candidates = _direct_candidates(source, version) + _pull_request_candidates(source, version)
    generated = _generated_candidates(root or Path.cwd(), source, version) if not candidates else []
    candidates += [(run, binding) for run, binding, _ in generated]

    newest, binding = _newest_candidate(candidates)
    jobs_value = _api_json(
        f"repos/{REPOSITORY}/actions/runs/{newest['id']}/attempts/{newest['run_attempt']}/jobs?per_page=100"
    )
    admitted = verify_run(newest, _pages(jobs_value), source, binding.run_head_sha)
    admitted["source_binding"] = _source_binding_record(binding)
    if binding.kind == "generated_manual_bump":
        evidence = next(evidence for run, _, evidence in generated if run["id"] == newest["id"])
        manual_steps_succeeded(admitted["jobs"], reviewed=evidence["transition"]["schema"] == REVIEWED_SCHEMA)
        metadata = [_api_object(f"repos/{REPOSITORY}/commits/{commit}") for commit in evidence["commits"]]
        validate_commit_metadata(metadata, evidence["commits"], binding.run_head_sha,
                                 reviewed=evidence["transition"]["schema"] == REVIEWED_SCHEMA)
        admitted["manual_bump"] = evidence | {"commit_metadata": metadata}
    _write_new_output(output, admitted)
    return newest["id"], newest["run_attempt"], source


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", required=True)
    parser.add_argument("--source", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.repository != REPOSITORY:
        parser.error(f"--repository must be exactly {REPOSITORY}")
    if not FULL_COMMIT_PATTERN.fullmatch(args.source):
        parser.error("--source must be a full lowercase 40-character commit")
    try:
        validate_version(args.version)
    except ValueError as error:
        parser.error(str(error))
    try:
        run_id, attempt, source = admit(args.source, args.version, args.output)
    except (RuntimeError, ValueError, OSError) as error:
        print(f"postpublication admission failed: {error}", file=sys.stderr)
        return 1
    print(f"{run_id}\t{attempt}\t{source}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
