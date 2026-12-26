"""Bind macOS evidence to one exact pull request and checkout."""

import re

REPO = "yukiyukiyukihiro/KatanA"
OWNER_ID = 58550284
_SHA = re.compile(r"[0-9a-f]{40}\Z")


def _sha(value: object, label: str) -> str:
    if not isinstance(value, str) or not _SHA.fullmatch(value):
        raise ValueError(f"invalid {label}")
    return value


def _tree(record: dict, label: str) -> str:
    try:
        return _sha(record["commit"]["tree"]["sha"], f"{label} tree")
    except (KeyError, TypeError):
        raise ValueError(f"invalid {label} tree") from None


def _parents(record: dict) -> list[str]:
    parents = record.get("parents") if isinstance(record, dict) else None
    if not isinstance(parents, list) or len(parents) != 2:
        raise ValueError("merge commit must have exactly two parents")
    return [_sha(parent.get("sha"), "parent") if isinstance(parent, dict) else _sha(None, "parent")
            for parent in parents]


def _validate_pr(event: str, number: int, pr: dict, base: str, head: str) -> None:
    user = pr.get("user") if isinstance(pr, dict) else None
    if (not isinstance(pr, dict) or pr.get("number") != number or not isinstance(user, dict)
            or type(user.get("id")) is not int or user["id"] != OWNER_ID):
        raise ValueError("pull request identity is invalid")
    base_info, head_info = pr.get("base"), pr.get("head")
    if not isinstance(base_info, dict) or not isinstance(head_info, dict):
        raise ValueError("pull request refs are missing")
    base_repo, head_repo = base_info.get("repo"), head_info.get("repo")
    if (not isinstance(base_repo, dict) or not isinstance(head_repo, dict) or
            base_repo.get("full_name") != REPO or head_repo.get("full_name") != REPO or
            base_info.get("ref") != "master" or
            not isinstance(head_info.get("ref"), str) or not head_info["ref"].startswith("release/") or
            base_info.get("sha") != base or head_info.get("sha") != head):
        raise ValueError("pull request repository, refs, or SHAs do not match")
    expected = ("open", True) if event == "collect" else ("open", False)
    if event != "push" and (pr.get("state"), pr.get("draft")) != expected:
        raise ValueError("collect requires Draft or pull_request requires Ready PR")
    if event == "push" and (pr.get("state"), pr.get("merged")) != ("closed", True):
        raise ValueError("push requires a merged PR")


def _validate_commits(event: str, pr: dict, base: str, head: str, commit: dict,
                     revision: dict, checkout_tree: str) -> None:
    if not isinstance(commit, dict) or not isinstance(revision, dict):
        raise ValueError("commit records are invalid")
    if _sha(commit.get("sha"), "commit") != head or _tree(commit, "commit") != checkout_tree:
        raise ValueError("PR head commit does not match checkout tree")
    if _tree(revision, "revision") != checkout_tree:
        raise ValueError("revision tree does not match checkout tree")
    if event == "collect" and revision != commit:
        raise ValueError("collect revision must equal commit evidence")
    if event in {"pull_request", "push"}:
        if _parents(revision) != [base, head]:
            raise ValueError("merge parents do not match base/head")
    if event == "push":
        if _sha(pr.get("merge_commit_sha"), "merge commit") != _sha(revision.get("sha"), "revision"):
            raise ValueError("merge commit does not match revision")


def bind(event: str, number: int, pr: dict, base: str, head: str,
         commit: dict, revision: dict, *, checkout_tree: str) -> dict:
    if event not in {"collect", "pull_request", "push"} or type(number) is not int or number <= 0:
        raise ValueError("invalid event or pull request number")
    base, head, checkout_tree = (_sha(value, label) for value, label in
                                 ((base, "base"), (head, "head"), (checkout_tree, "checkout tree")))
    _validate_pr(event, number, pr, base, head)
    _validate_commits(event, pr, base, head, commit, revision, checkout_tree)
    return {"repo": REPO, "pr": number, "base": base, "head": head, "tree": checkout_tree}
