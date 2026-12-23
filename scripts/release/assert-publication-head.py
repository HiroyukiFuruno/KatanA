"""公開直前に検証した master と最新 CI が引き続き同一かを確認する。"""
import json
import os
from pathlib import Path
import subprocess
import sys

from ci_run_admission import WORKFLOW, verify_identity
from document_host_io import decode, read, require
from postpublication_source_binding import REPOSITORY, validate_version
from publication_candidates import _api_object
from published_git_source import git_workspace_version


def check(receipt, source, master, latest, runs, refs, tag, force):
    require(master == receipt["source_commit"] == source, "master changed before publication")
    require(receipt["repository"] == REPOSITORY and receipt["workflow"] == WORKFLOW,
            "source verification belongs to a different repository or workflow")
    attempt = verify_identity(latest, source, receipt["run_id"], REPOSITORY)
    require(attempt == receipt["run_attempt"], "source CI was rerun")
    candidates = [row for row in runs if row["event"] in {"push", "workflow_dispatch"}
                  and row["headSha"] == source]
    require(candidates and max(candidates, key=lambda r: (r["createdAt"], r["databaseId"]))["databaseId"]
            == receipt["run_id"], "a newer source CI run exists")
    require(isinstance(refs, list), "release refs unavailable")
    existing = [row for row in refs if row["ref"] == f"refs/tags/{tag}"]
    if existing:
        require(force and len(existing) == 1 and existing[0]["object"]["sha"] == source,
                "publication tag already exists or points elsewhere")


def main():
    receipt_path, source, tag = sys.argv[1:]
    validate_version(tag)
    receipt = decode(read(Path(receipt_path)))
    require(git_workspace_version(Path.cwd(), source) == tag, "release version changed")
    require(subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() == source,
            "release checkout changed")
    latest = _api_object(f"repos/{REPOSITORY}/actions/runs/{receipt['run_id']}")
    runs = json.loads(subprocess.check_output([
        "gh", "run", "list", "--repo", REPOSITORY, "--commit", source,
        "--workflow", "test-and-build.yml", "--limit", "50",
        "--json", "headSha,event,createdAt,databaseId"], timeout=60))
    refs = json.loads(subprocess.check_output([
        "gh", "api", f"repos/{REPOSITORY}/git/matching-refs/tags/{tag}"], timeout=60))
    master = _api_object(f"repos/{REPOSITORY}/git/ref/heads/master")["object"]["sha"]
    force = os.environ.get("GITHUB_EVENT_NAME") == "workflow_dispatch" and os.environ.get("FORCE") == "true"
    check(receipt, source, master, latest, runs, refs, tag, force)
    print(f"Verified source={source} CI={receipt['run_id']}/{receipt['run_attempt']} tree={receipt['source_tree']}")


if __name__ == "__main__":
    main()
