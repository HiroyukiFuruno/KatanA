from __future__ import annotations

import json
import subprocess
from postpublication_source_binding import PreMergePullRequestRun
from postpublication_source_binding import REPOSITORY
from postpublication_source_binding import SourceBinding
from postpublication_source_binding import bind_workflow_run
from postpublication_source_binding import parse_utc_timestamp
from postpublication_source_binding import select_merged_pull_request
from publication_jobs import API_TIMEOUT_SECONDS, _positive


def _api_json(endpoint: str) -> object:
    try:
        # WHY: CIにあるghを使い、開発端末専用のrtkを実行条件にしない。
        result = subprocess.run(
            ["gh", "api", "--paginate", "--slurp", endpoint],
            check=False, capture_output=True, text=True, timeout=API_TIMEOUT_SECONDS,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        raise RuntimeError(f"GitHub API request failed: {error}") from error
    if result.returncode:
        raise RuntimeError(f"GitHub API request failed ({result.returncode}): {result.stderr.strip()}")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("GitHub API returned invalid JSON") from error


def _pages(value: object) -> list:
    # gh --slurp はページ単位の JSON object を配列で返す。
    if not isinstance(value, list) or not value or any(not isinstance(page, dict) for page in value):
        raise ValueError("GitHub API pagination response is invalid")
    return value


def _run_sort_key(run: object, source: str) -> tuple[float, int]:
    if not isinstance(run, dict) or run.get("head_sha") != source:
        raise ValueError("candidate run metadata is invalid")
    run_id, attempt = run.get("id"), run.get("run_attempt")
    created_at = run.get("created_at")
    if (not _positive(run_id) or not _positive(attempt) or not isinstance(created_at, str)):
        raise ValueError("candidate run identity or creation time is invalid")
    parsed = parse_utc_timestamp(created_at, "candidate run creation")
    try:
        timestamp = parsed.timestamp()
    except (OverflowError, OSError, ValueError) as error:
        raise ValueError("candidate run creation time is out of range") from error
    return timestamp, run_id


def _candidate_runs(run_pages: list, source: str) -> list:
    candidates = []
    for page in run_pages:
        page_runs = page.get("workflow_runs")
        if not isinstance(page_runs, list):
            raise ValueError("workflow run page is invalid")
        for run in page_runs:
            if not isinstance(run, dict):
                raise ValueError("workflow run candidate is invalid")
            if run.get("head_sha") != source:
                continue
            _run_sort_key(run, source)
            candidates.append(run)
    return candidates


def _pull_request_numbers(pages: object) -> list[int]:
    if not isinstance(pages, list):
        raise ValueError("associated pull request pages are invalid")
    numbers = set()
    for page in pages:
        if not isinstance(page, list):
            raise ValueError("associated pull request page is invalid")
        for pull_request in page:
            if not isinstance(pull_request, dict):
                raise ValueError("associated pull request record is invalid")
            number = pull_request.get("number")
            if not _positive(number):
                raise ValueError("associated pull request number is invalid")
            numbers.add(number)
    return sorted(numbers)


def _api_object(endpoint: str) -> dict:
    try:
        result = subprocess.run(
            ["gh", "api", endpoint], check=False, capture_output=True, text=True,
            timeout=API_TIMEOUT_SECONDS,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        raise RuntimeError(f"GitHub API request failed: {error}") from error
    if result.returncode:
        raise RuntimeError(f"GitHub API request failed ({result.returncode}): {result.stderr.strip()}")
    try:
        value = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("GitHub API returned invalid JSON") from error
    if not isinstance(value, dict):
        raise RuntimeError("GitHub API returned invalid pull request metadata")
    return value


def _is_release_pull_request(pull_request: dict, source: str) -> bool:
    if pull_request.get("merge_commit_sha") != source:
        return False
    head = pull_request.get("head")
    if isinstance(head, dict) and isinstance(head.get("ref"), str):
        return head["ref"].startswith("release/")
    return True


def _verified_pull_request(source: str, version: str) -> SourceBinding | None:
    pages = _api_json(f"repos/{REPOSITORY}/commits/{source}/pulls?per_page=100")
    pull_requests = []
    for number in _pull_request_numbers(pages):
        pull_request = _api_object(f"repos/{REPOSITORY}/pulls/{number}")
        if pull_request.get("number") != number:
            raise ValueError("associated pull request detail identity differs")
        if _is_release_pull_request(pull_request, source):
            pull_requests.append(pull_request)
    return select_merged_pull_request(pull_requests, source, version)


def _direct_candidates(source: str, version: str) -> list[tuple[dict, SourceBinding]]:
    run_pages = _pages(_api_json(
        f"repos/{REPOSITORY}/actions/workflows/build-and-release.yml/runs?head_sha={source}&per_page=100"
    ))
    candidates = []
    for run in _candidate_runs(run_pages, source):
        if run.get("event") != "workflow_dispatch":
            continue
        candidates.append((run, bind_workflow_run(run, source, version)))
    return candidates


def _pull_request_candidates(source: str, version: str) -> list[tuple[dict, SourceBinding]]:
    pull_request = _verified_pull_request(source, version)
    if pull_request is None or pull_request.head_branch == f"release/{version}-manual-bump":
        return []
    run_pages = _pages(_api_json(
        f"repos/{REPOSITORY}/actions/workflows/build-and-release.yml/runs?branch={pull_request.head_branch}&event=pull_request&head_sha={pull_request.run_head_sha}&per_page=100"
    ))
    candidates = []
    for run in _candidate_runs(run_pages, pull_request.run_head_sha):
        if run.get("event") != "pull_request":
            continue
        try:
            binding = bind_workflow_run(run, source, version, pull_request)
        except PreMergePullRequestRun:
            continue
        candidates.append((run, binding))
    return candidates


def _newest_candidate(candidates: list[tuple[dict, SourceBinding]]) -> tuple[dict, SourceBinding]:
    if not candidates:
        raise ValueError("no direct or merged-pull-request workflow run matches the published tag")
    return max(candidates, key=lambda item: _run_sort_key(item[0], item[1].run_head_sha))
