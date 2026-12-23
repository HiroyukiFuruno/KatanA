"""WinGet の重複検査と、提出に使うアカウントの fork の観測。"""

import json
import os
import re
import subprocess
import sys
from urllib.parse import urlencode

UPSTREAM = "microsoft/winget-pkgs"
PACKAGE = "HiroyukiFuruno.katana-desktop"
MANIFEST = "manifests/h/HiroyukiFuruno/katana-desktop"
FAILED_READ = (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError)


def github(path):
    # 送信先は固定し、gh の失敗出力やユーザー名は結果に含めない。
    env = {**os.environ, "GH_TOKEN": os.environ["WINGET_GH_TOKEN"]}
    raw = subprocess.run(
        ["gh", "api", "--hostname", "github.com", path], env=env, check=True,
        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=30,
    )
    return json.loads(raw.stdout)


def directory_versions(entries):
    if not isinstance(entries, list) or not entries or len(entries) >= 1000:
        raise ValueError("incomplete directory listing")
    if any(not isinstance(item, dict) or not isinstance(item.get("name"), str)
           or item.get("type") != "dir" for item in entries):
        raise ValueError("unexpected manifest directory")
    return {item["name"] for item in entries}


def pending(version, get):
    query = urlencode({"q": f'repo:{UPSTREAM} is:pr is:open "{PACKAGE}"', "per_page": 100})
    result = get("search/issues?" + query)
    rows = result["items"]
    if (result["incomplete_results"] is not False or not isinstance(rows, list)
            or type(result["total_count"]) is not int or len(rows) != result["total_count"]):
        raise ValueError("incomplete pull request search")
    for item in rows:
        number = item["number"]
        if type(number) is not int or number <= 0 or item["state"] != "open":
            raise ValueError("unexpected pull request")
        files = get(f"repos/{UPSTREAM}/pulls/{number}/files?per_page=100")
        if not isinstance(files, list) or not files or len(files) >= 100:
            raise ValueError("incomplete pull request file list")
        for file in files:
            path = file["filename"]
            if not isinstance(path, str):
                raise ValueError("invalid manifest path")
            if path.casefold().startswith(f"{MANIFEST}/{version}/".casefold()):
                return True
    return False


def fork_status(get):
    try:
        login = get("user")["login"]
        if not re.fullmatch(r"[A-Za-z0-9-]{1,39}", login):
            return "unknown"
        fork = get(f"repos/{login}/winget-pkgs")
        if (fork["fork"] is not True or fork["parent"]["full_name"].lower() != UPSTREAM
                or fork["owner"]["login"].casefold() != login.casefold()):
            return "unknown"
        branch = fork["default_branch"]
        base = fork["parent"]["default_branch"]
        if not all(re.fullmatch(r"[\w.-]+", value) for value in (branch, base)):
            return "unknown"
        result = get(f"repos/{UPSTREAM}/compare/{base}...{login}:{branch}?per_page=1")
        ahead, behind = result["ahead_by"], result["behind_by"]
        if any(type(n) is not int or n < 0 for n in (ahead, behind)):
            return "unknown"
        if behind:
            return "diverged" if ahead else "behind"
        return "ahead" if ahead else "synchronized"
    except FAILED_READ + (AttributeError,):
        return "unknown"


def classify(version, get=github):
    try:
        if not re.fullmatch(r"\d+\.\d+\.\d+", version):
            raise ValueError("version")
        versions = directory_versions(get(f"repos/{UPSTREAM}/contents/{MANIFEST}"))
        if version in versions:
            return "already_published", "not_checked"
        if pending(version, get):
            return "submission_pending", "not_checked"
    except FAILED_READ:
        return "submission_state_unknown", "not_checked"
    return "submit", fork_status(get)


if __name__ == "__main__":
    print(*classify(sys.argv[1]))
