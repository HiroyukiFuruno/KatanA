"""同じ実行内で GitHub が引き継いだ成功ジョブの実行元を検証する。"""

from document_host_io import integer, moment, require, sha
from postpublication_source_binding import REPOSITORY, WORKFLOW
from publication_candidates import _api_json, _api_object, _pages

PLATFORMS = {"linux": "Linux", "macos": "macOS", "windows": "Windows"}


def one(items, name):
    matched = [item for item in items if item.get("name") == name]
    require(len(matched) == 1, f"missing or duplicate item: {name}")
    return matched[0]


def successful(item):
    require(item.get("status") == "completed" and item.get("conclusion") == "success",
            f"build or startup step did not succeed: {item.get('name')}")
    start, end = (moment(item[key], key) for key in ("started_at", "completed_at"))
    require(start <= end, "invalid execution interval")
    return start, end


def job_at(jobs, run, attempt, name):
    job = one([item for item in jobs if item.get("run_attempt") == attempt], name)
    require(job["run_id"] == run["id"] and job["head_sha"] == run["head_sha"]
            and type(job["run_attempt"]) is int, "job belongs to another run or revision")
    integer(job["id"], "job id", minimum=1)
    successful(job)
    return job


def producer(jobs, run, attempt, name):
    require(0 < attempt <= run["run_attempt"], "producer attempt outside release run")
    original = job_at(jobs, run, attempt, name)
    # GitHub が成功を引き継ぐとジョブ ID は変わるが、実際の実行時刻と手順は同じ。
    current = job_at(jobs, run, run["run_attempt"], name)
    require(successful(original) == successful(current) and original["steps"] == current["steps"],
            "current attempt did not inherit the declared producer")
    previous = [item for item in jobs if item["name"] == name and item["run_attempt"] < attempt]
    require(all(item["started_at"] != original["started_at"] for item in previous),
            "manifest names a copied job instead of its producer")
    return original


def artifact_for(items, run, job, action, name):
    item = one(items, name)
    owner = item["workflow_run"]
    require(owner["id"] == run["id"] and owner["head_sha"] == run["head_sha"]
            and owner["repository_id"] == owner["head_repository_id"] == run["repository"]["id"]
            and item.get("expired") is False, f"artifact unavailable or from another source: {name}")
    start, end = successful(one(job["steps"], action))
    require(start <= moment(item["created_at"], name) <= end, f"artifact outside upload step: {name}")
    digest = item["digest"]
    require(isinstance(digest, str) and digest.startswith("sha256:"), "artifact digest missing")
    sha(digest[7:], name)
    return {"id": integer(item["id"], name, minimum=1), "digest": digest}


def startup(jobs, run, platform, job):
    if platform != "macos":
        step = one(job["steps"], f"Smoke launch packaged {PLATFORMS[platform]} app")
        successful(step)
        return [job["id"]]
    checks = []
    for arch in ("arm64", "x86_64"):
        smoke = job_at(jobs, run, run["run_attempt"], f"Smoke macOS ({arch})")
        download = one(smoke["steps"], "Download universal macOS artifact")
        launch = one(smoke["steps"], "Native clean-runner startup smoke")
        require(successful(job)[1] <= successful(download)[0] <= successful(download)[1] <= successful(launch)[0],
                "startup verification did not follow this macOS build")
        checks.append(smoke["id"])
    return checks


def evidence(run, jobs, items, attempts):
    require(run["path"] == WORKFLOW and run["event"] in {"workflow_dispatch", "pull_request", "push"}
            and all(run[key]["full_name"] == REPOSITORY for key in ("repository", "head_repository")),
            "unexpected workflow or repository")
    require(set(attempts) == set(PLATFORMS), "incomplete attempt map")
    result = {}
    identifiers = set()
    for platform, label in PLATFORMS.items():
        attempt = integer(attempts[platform], "producer attempt", minimum=1)
        job = producer(jobs, run, attempt, f"Build {label}")
        manifest = artifact_for(items, run, job, f"Upload generated {label} payload identity",
                                f"artifacts-identity-{platform}")
        package = artifact_for(items, run, job, f"Upload {label} Artifacts", f"artifacts-{platform}")
        identifiers.update((manifest["id"], package["id"]))
        result[platform] = {"attempt": attempt, "job": job["id"], "manifest": manifest, "package": package,
                            "startup_jobs": startup(jobs, run, platform, job)}
    require(len(identifiers) == 6, "duplicate build artifact ID")
    return result


def github_producers(run_id, attempt, attempts):
    endpoint = f"repos/{REPOSITORY}/actions/runs/{run_id}"
    run = _api_object(endpoint)
    require(str(run["id"]) == run_id and str(run["run_attempt"]) == attempt, "release attempt changed")
    def listing(suffix, key):
        pages = _pages(_api_json(f"{endpoint}/{suffix}per_page=100"))
        rows = [item for page in pages for item in page[key]]
        require(len(rows) == pages[0]["total_count"], f"incomplete {key}")
        return rows
    return evidence(run, listing("jobs?filter=all&", "jobs"), listing("artifacts?", "artifacts"), attempts)
