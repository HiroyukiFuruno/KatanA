from __future__ import annotations

import re
from postpublication_source_binding import REPOSITORY
from postpublication_source_binding import WORKFLOW


REQUIRED_JOBS = frozenset((
    "Preflight Check", "Build Linux", "Build macOS", "Build Windows",
    "Smoke macOS (x86_64)", "Smoke macOS (arm64)", "Publish Release",
))
OPTIONAL_JOBS = frozenset((
    "Compare Windows packaged startup (Server 2022)",
    "Audit and clean published release branches",
))
API_TIMEOUT_SECONDS = 30
TERMINAL_JOB_CONCLUSIONS = frozenset((
    "success", "failure", "neutral", "cancelled", "skipped", "timed_out",
    "action_required", "stale", "startup_failure",
))
FULL_COMMIT_PATTERN = re.compile(r"[0-9a-f]{40}")


def _positive(value: object) -> bool:
    return type(value) is int and value > 0


def _validate_run_metadata(run: object, run_head_sha: str) -> tuple[dict, int, int]:
    if not isinstance(run_head_sha, str) or not FULL_COMMIT_PATTERN.fullmatch(run_head_sha):
        raise ValueError("workflow run head commit is invalid")
    if not isinstance(run, dict) or not _positive(run.get("id")) or not _positive(run.get("run_attempt")):
        raise ValueError("run metadata identity is invalid")
    if (not isinstance(run.get("head_sha"), str) or run.get("head_sha") != run_head_sha
            or run.get("path") != WORKFLOW
            or run.get("event") not in {"workflow_dispatch", "pull_request"}
            or run.get("status") != "completed"
            or not isinstance(run.get("conclusion"), str)
            or run.get("conclusion") not in {"success", "failure", "cancelled"}):
        raise ValueError("run source, workflow, event, or terminal state does not match")
    repository = run.get("repository")
    head_repository = run.get("head_repository")
    if (not isinstance(repository, dict) or repository.get("full_name") != REPOSITORY
            or not isinstance(head_repository, dict)
            or head_repository.get("full_name") != REPOSITORY):
        raise ValueError("run repository does not match")
    return run, run["id"], run["run_attempt"]


def _flatten_job_pages(pages: object) -> list:
    if not isinstance(pages, list) or not pages:
        raise ValueError("attempt job pages are missing")
    jobs = []
    for page in pages:
        if not isinstance(page, dict) or not isinstance(page.get("jobs"), list):
            raise ValueError("attempt job page is invalid")
        jobs.extend(page["jobs"])
    if not jobs:
        raise ValueError("attempt jobs are empty")
    return jobs


def _validate_job_identity(job: object, run_id: int, attempt: int, source: str,
                           seen_ids: set) -> str:
    if not isinstance(job, dict) or not _positive(job.get("id")) or job["id"] in seen_ids:
        raise ValueError("job identity is invalid or duplicated")
    seen_ids.add(job["id"])
    if (type(job.get("run_id")) is not int or job["run_id"] != run_id
            or type(job.get("run_attempt")) is not int or job["run_attempt"] != attempt
            or not isinstance(job.get("head_sha"), str) or job.get("head_sha") != source):
        raise ValueError("job belongs to a different run, attempt, or source")
    name = job.get("name")
    if not isinstance(name, str) or name not in REQUIRED_JOBS | OPTIONAL_JOBS | {"Confirm merged source CI", "Generate reviewed version"}:
        raise ValueError(f"unknown job name: {name}")
    return name


def _collect_named_jobs(jobs: list, run_id: int, attempt: int, source: str) -> dict:
    seen_ids, seen_names = set(), set()
    by_name = {}
    for job in jobs:
        name = _validate_job_identity(job, run_id, attempt, source, seen_ids)
        if name in seen_names:
            raise ValueError(f"duplicate job name: {name}")
        seen_names.add(name)
        by_name[name] = job
    return by_name


def _validate_required_jobs(by_name: dict) -> None:
    missing = REQUIRED_JOBS - set(by_name)
    if missing:
        raise ValueError(f"required jobs are missing: {', '.join(sorted(missing))}")
    for name in REQUIRED_JOBS:
        job = by_name[name]
        if job.get("status") != "completed" or job.get("conclusion") != "success":
            raise ValueError(f"required job did not succeed: {name}")


def _optional_job_results(by_name: dict) -> dict:
    results = {}
    for name in sorted(OPTIONAL_JOBS):
        if name not in by_name:
            results[name] = {"status": "not_present", "conclusion": None}
            continue
        job = by_name[name]
        if (job.get("status") != "completed"
                or not isinstance(job.get("conclusion"), str)
                or job.get("conclusion") not in TERMINAL_JOB_CONCLUSIONS):
            raise ValueError(f"optional job has an invalid terminal state: {name}")
        results[name] = {"status": job["status"], "conclusion": job["conclusion"]}
    return results


def verify_run(run: dict, pages: list, source: str, run_head_sha: str | None = None) -> dict:
    if not isinstance(source, str) or not FULL_COMMIT_PATTERN.fullmatch(source):
        raise ValueError("full source commit is invalid")
    expected_head = run_head_sha or source
    run, run_id, attempt = _validate_run_metadata(run, expected_head)
    jobs = _flatten_job_pages(pages)
    by_name = _collect_named_jobs(jobs, run_id, attempt, expected_head)
    _validate_required_jobs(by_name)
    steps = by_name["Publish Release"].get("steps", [])
    if any(s.get("name") == "Stage verified candidate for a publication retry" for s in steps):
        generator = by_name.get("Generate reviewed version", {})
        conclusion = "success" if expected_head != source and run["event"] == "workflow_dispatch" else "skipped"
        if generator.get("status") != "completed" or generator.get("conclusion") != conclusion:
            raise ValueError("unexpected version generation result")
        ci = by_name.get("Confirm merged source CI", {})
        if ci.get("status") != "completed" or ci.get("conclusion") != "success":
            raise ValueError("publication step lacks source CI")
        for label in ("Verify generated publication identities", "Create or Update GitHub Release", "Attest Artifacts"):
            selected = [step for step in steps if step.get("name") == label]
            if len(selected) != 1 or selected[0].get("status") != "completed" or selected[0].get("conclusion") != "success":
                raise ValueError(f"publication step did not succeed: {label}")
    return {
        "run": run,
        "jobs": jobs,
        "optional_job_results": _optional_job_results(by_name),
    }
