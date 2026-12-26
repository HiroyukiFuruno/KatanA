"""所有元の API から Draft、検査対象、提出者とマージの対応を取り直す。"""
import json
import os
from pathlib import Path
import subprocess
import time

from binding import REPO, OWNER_ID, bind
from receipt import canonical, choose, policy, report, require


def command(*args):
    return list(args) if os.environ.get("GITHUB_ACTIONS") == "true" else ["rtk", "proxy", *args]


def git(*args):
    return subprocess.check_output(command("git", *args), text=True, timeout=45).strip()


def api(path, *, pages=False, post=None):
    cmd = command("gh", "api", "--hostname", "github.com")
    if pages:
        cmd.extend(["--paginate", "--slurp"])
    if post is not None:
        cmd.extend(["--method", "POST", "--input", "-"])
    return json.loads(subprocess.check_output(cmd + [path], input=post, timeout=45))


def remote(path, **kwargs):
    return api(f"repos/{REPO}/{path}", **kwargs)


def master():
    return remote("git/ref/heads/master")["object"]["sha"]


def identify(event, number, base, head):
    actual = git("rev-parse", "HEAD")
    tree = git("rev-parse", "HEAD^{tree}")
    if event == "collect":
        require(not git("status", "--porcelain", "--untracked-files=all") and actual == head)
    pr = remote(f"pulls/{number}")
    require(pr["user"]["type"] == "User")
    require(master() == (actual if event == "push" else base))
    commit = remote(f"commits/{head}")
    # WHY: pull_request の一時的なマージコミットは REST で取得できない場合がある。
    revision = commit if event == "collect" else {
        "sha": actual, "commit": {"tree": {"sha": tree}},
        "parents": [{"sha": p} for p in git("show", "-s", "--format=%P", "HEAD").split()],
    }
    require(commit["commit"]["verification"]["verified"] is True and revision["sha"] == actual)
    scope = bind(event, number, pr, base, head, commit, revision, checkout_tree=tree)
    if event == "collect":
        require(git("merge-base", base, head) == base)
    return {**scope, **policy(Path.cwd())}


def context(event, payload):
    require(payload["repository"]["full_name"] == REPO and git("status", "--porcelain") == "")
    if event == "pull_request":
        pr = payload["pull_request"]
        return identify(event, payload["number"], pr["base"]["sha"], pr["head"]["sha"])
    require(event == "push" and payload["ref"] == "refs/heads/master")
    require(payload["after"] == git("rev-parse", "HEAD"))
    pulls = remote(f"commits/{payload['after']}/pulls")
    selected = [pr for pr in pulls if pr["merge_commit_sha"] == payload["after"]]
    require(len(selected) == 1)
    pr = selected[0]
    return identify(event, pr["number"], payload["before"], pr["head"]["sha"])


def comments(number):
    pages = remote(f"issues/{number}/comments?per_page=100", pages=True)
    return [comment for page in pages for comment in page]


def current_evidence(target):
    c, data = choose(comments(target["pr"]), target, int(time.time()))
    latest = remote(f"issues/comments/{c['id']}")
    require(latest["body"] == c["body"])
    require(latest["issue_url"] == f"https://api.github.com/repos/{REPO}/issues/{target['pr']}")
    checked, _ = choose([latest], target, int(time.time()))
    return checked["id"], data


def publish(data):
    target = data["target"]
    who = api("user")
    require(type(who.get("id")) is int and who["id"] == OWNER_ID and who.get("type") == "User")
    pr = target["pr"]
    require(identify("collect", pr, target["base"], target["head"]) == target)
    try:
        choose(comments(pr), target, int(time.time()))
    except ValueError:
        pass
    else:
        raise ValueError("already submitted")
    body = report(data)
    submitted = remote(f"issues/{pr}/comments", post=canonical({"body": body}).encode())
    require(submitted["body"] == body and current_evidence(target) == (submitted["id"], data))
    print(submitted["html_url"])
