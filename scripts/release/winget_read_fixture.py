"""任意同期の単体検査で受け取る GitHub の応答。"""

import os
import sys
import json

PACKAGE = "manifests/h/HiroyukiFuruno/katana-desktop"


def response(path, mode):
    if "/contents/" in path:
        if mode == "unavailable":
            print(os.environ["WINGET_GH_TOKEN"], file=sys.stderr)
            raise SystemExit(1)
        return [{"name": "0.22.43" if mode == "published" else "0.22.42", "type": "dir"}]
    if path.startswith("search/issues?"):
        return {"incomplete_results": mode == "partial", "total_count": 1,
                "items": [{"number": 9, "state": "open"}]}
    if "/pulls/9/files?" in path:
        version = "0.22.43" if mode == "pending" else "0.22.430"
        return [{"filename": f"{PACKAGE}/{version}/package.yaml"}]
    if path == "user":
        if mode == "unknown-fork":
            raise SystemExit(1)
        return {"login": "publisher"}
    if path == "repos/publisher/winget-pkgs":
        return {"fork": True, "owner": {"login": "publisher"}, "default_branch": "master",
                "parent": {"full_name": "microsoft/winget-pkgs", "default_branch": "master"}}
    if "/compare/master...publisher:master?" in path:
        return {"ahead_by": 0, "behind_by": 117 if mode in {"behind", "create-ref-failure"} else 0}
    raise ValueError(path)


if __name__ == "__main__":
    print(json.dumps(response(sys.argv[-1], os.environ["KOMAC_MODE"])))
