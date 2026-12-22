"""Create a single compare-and-swap version commit through GitHub's verified API."""
from __future__ import annotations

import base64
import json
import time
from pathlib import Path
import subprocess
import sys

from manual_bump_transition import COMMIT, REPOSITORY
from reviewed_version_files import reviewed_files

QUERY = '''mutation($input: CreateCommitOnBranchInput!) {
  createCommitOnBranch(input: $input) { commit { oid } }
}'''


def build_request(root: Path, trigger: str, version: str) -> dict:
    if not COMMIT.fullmatch(trigger):
        raise ValueError("expected head must be a full commit")
    expected = reviewed_files(root, trigger, version)
    additions = []
    for path in expected:
        file = root / path
        if file.is_symlink() or not file.is_file() or file.read_text() != expected[path]:
            raise ValueError("version file does not match the exact validated change")
        additions.append({"path": path, "contents": base64.b64encode(file.read_bytes()).decode("ascii")})
    return {"query": QUERY, "variables": {"input": {
        "branch": {"repositoryNameWithOwner": "HiroyukiFuruno/KatanA", "branchName": f"release/{version}-manual-bump"},
        "expectedHeadOid": trigger, "message": {"headline": f"chore: {version}のリリース準備"},
        "fileChanges": {"additions": additions},
    }}}


def parse_response(response: object) -> str:
    if not isinstance(response, dict) or response.get("errors"):
        raise ValueError("GitHub rejected the atomic version commit")
    try:
        oid = response["data"]["createCommitOnBranch"]["commit"]["oid"]
    except (KeyError, TypeError) as error:
        raise ValueError("atomic version commit response is incomplete") from error
    if not isinstance(oid, str) or not COMMIT.fullmatch(oid):
        raise ValueError("atomic version commit ID is invalid")
    return oid


def create_branch(branch: str, trigger: str) -> None:
    body = {"ref": f"refs/heads/{branch}", "sha": trigger}
    subprocess.run(["gh", "api", "--method", "POST", f"repos/{REPOSITORY}/git/refs", "--input", "-"],
                   input=json.dumps(body), text=True, check=True, stdout=subprocess.DEVNULL, timeout=60)


def reviewed_merge(trigger: str, generated: str, branch: str) -> str:
    from publication_candidates import _api_object
    print(f"Ready for a Draft PR from {branch} at {generated}", file=sys.stderr, flush=True)
    for _ in range(600):
        head = _api_object(f"repos/{REPOSITORY}/git/ref/heads/master")["object"]["sha"]
        if head != trigger:
            if not COMMIT.fullmatch(head):
                raise ValueError("invalid master commit")
            merged = _api_object(f"repos/{REPOSITORY}/commits/{head}")
            if ([p["sha"] for p in merged["parents"]] != [trigger, generated]
                    or merged["commit"]["verification"]["verified"] is not True):
                raise ValueError("master moved without the expected verified merge")
            return head
        time.sleep(30)
    raise ValueError("reviewed version merge not observed")


def main() -> None:
    trigger, version = sys.argv[1:]
    request = build_request(Path.cwd(), trigger, version)
    branch = request["variables"]["input"]["branch"]["branchName"]
    create_branch(branch, trigger)
    result = subprocess.run(["gh", "api", "graphql", "--input", "-"],
                            input=json.dumps(request), text=True, capture_output=True, timeout=120)
    if result.returncode:
        raise SystemExit("GitHub rejected the atomic version commit")
    generated = parse_response(json.loads(result.stdout))
    print(reviewed_merge(trigger, generated, branch))


if __name__ == "__main__":
    main()
