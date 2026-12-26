"""Apple Silicon 検査の公開可能な項目だけを厳密に検査する。"""

import hashlib
import json
import re
from datetime import datetime
from pathlib import Path

from binding import OWNER_ID
from plan import steps

MARK = "<!-- katana-macos-ci-v1 -->\n"
DAY = 86400
SHA = re.compile("[a-f0-9]{64}")
LOCKS = ["Cargo.lock", "scripts/screenshot/Cargo.lock"]
# WHY: run.sh と同じ警告設定を適用し、同じリリース依存を二度ビルドさせない。
SETTINGS = {"CARGO_BUILD_JOBS": "6", "JOBS": "2", "CARGO_INCREMENTAL": "0",
            "RUSTFLAGS": "-D warnings", "RUST_TEST_THREADS": "2", "CARGO_TERM_COLOR": "always",
            "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
            "CARGO_PROFILE_DEV_STRIP": "none", "CARGO_PROFILE_TEST_STRIP": "none"}


def canonical(obj):
    return json.dumps(obj, ensure_ascii=True, sort_keys=True, separators=(",", ":"), allow_nan=False)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def policy(root: Path) -> dict:
    files = [*LOCKS, ".github/workflows/test-and-build.yml",
             ".github/workflows/html-failure-diagnostics.yml",
             ".github/workflows/release-readiness.yml", ".github/workflows/macos-evidence.yml"]
    manifest = {p: digest((root / p).read_bytes()) for p in files}
    return {"plan": digest(canonical([steps(), SETTINGS]).encode()), "inputs": manifest}


def require(condition):
    if not condition:
        raise ValueError("macOS evidence does not match")


def valid_hash(value):
    require(isinstance(value, str) and SHA.fullmatch(value) and len(set(value)) > 1)


def positive(n):
    require(type(n) is int and 0 < n < 2**53)


def check_platform(tools):
    require(set(tools) == {"arch", "system", "rust", "coverage", "llvm", "sweep", "just", "python"})
    require(tools["arch"] == "arm64" and tools["coverage"] == "1.99.1")
    require(tools["llvm"] == "0.9.1" and tools["sweep"] == "0.8.0")
    for field in ("system", "rust", "just", "python"):
        require(re.fullmatch(r"[0-9]{1,3}\.[0-9]{1,3}(?:\.[0-9]{1,3})?", tools[field]))
    require(tools["system"].split(".")[0] == "27")
    require(tools["rust"] == "1.100.1" and tools["python"].startswith("3.14."))
    require(tools["just"] == "1.59.0")


def check_run(results):
    phases = [label for label, _ in steps()]
    require(isinstance(results, list) and len(results) == len(phases))
    for phase, record in zip(phases, results):
        require(set(record) == {"phase", "sha256", "elapsed_ms", "exit"})
        require(record["phase"] == phase and type(record["exit"]) is int and record["exit"] == 0)
        positive(record["elapsed_ms"])
        valid_hash(record["sha256"])


def check_measurements(details):
    require(set(details) == {"workspace", "coverage", "harness", "frames", "inventory", "document"})
    # WHY: #458 の実行全体の集計。UI ライブラリ単体の合計とは異なる。
    for task, minimum in (("workspace", 2671), ("coverage", 2661), ("harness", 58)):
        require(set(details[task]) == {"passed", "failed", "ignored"})
        positive(details[task]["passed"])
        require(details[task]["passed"] >= minimum)
        require(type(details[task]["failed"]) is int and details[task]["failed"] == 0)
        require(type(details[task]["ignored"]) is int and details[task]["ignored"] >= 0)
        require(details[task]["ignored"] <= (0 if task == "harness" else 11))
    require(isinstance(details["frames"], list))
    require(details["document"] == "100%" and len(details["frames"]) == 13)
    for item in details["frames"]:
        valid_hash(item)
    valid_hash(details["inventory"])


def check_data(data, expected, now):
    require(set(data) == {"target", "tools", "start", "end", "results", "measured"})
    require(canonical(data["target"]) == canonical(expected))
    positive(data["start"])
    positive(data["end"])
    require(now - DAY <= data["start"] < data["end"] <= now)
    check_platform(data["tools"])
    check_run(data["results"])
    check_measurements(data["measured"])
    total = sum(item["elapsed_ms"] for item in data["results"])
    require(total <= (data["end"] - data["start"] + 1) * 1000)


def owner(comment):
    user = comment.get("user") or {}
    return type(user.get("id")) is int and user.get("id") == OWNER_ID and user.get("type") == "User"


def report(data):
    values = data["measured"]
    header = (f"Apple Silicon でコミット `{data['target']['head']}` を検査しました。"
              f"通常試験 {values['workspace']['passed']} 件、画面検査基盤 {values['harness']['passed']} 件、"
              f"カバレッジ計測時 {values['coverage']['passed']} 件が成功し、文書表示の対象行を 100% 実行しました。")
    return MARK + header + "\n\n<details><summary>照合用の記録</summary>\n\n```json\n" + canonical(data) + "\n```\n</details>"


def read_comment(c, expected, now):
    require(owner(c) and c["created_at"] == c["updated_at"])
    posted = int(datetime.strptime(c["created_at"], "%Y-%m-%dT%H:%M:%S%z").timestamp())
    require(now - DAY <= posted <= now and c["body"].startswith(MARK))
    _, start, payload = c["body"].partition("\n```json\n")
    require(start)
    data = json.loads(payload.partition("\n```")[0])
    check_data(data, expected, now)
    require(c["body"] == report(data))
    require(data["end"] <= posted)
    positive(c["id"])
    return data


def choose(comments, expected, now):
    accepted = []
    for c in comments:
        if not isinstance(c, dict) or not owner(c) or not str(c.get("body")).startswith(MARK):
            continue
        try:
            data = read_comment(c, expected, now)
        except (ValueError, TypeError, KeyError, AttributeError, OverflowError, RecursionError):
            continue
        accepted.append((c, data))
    require(len(accepted) == 1)
    c, data = accepted[0]
    require(sum(other.get("id") == c["id"] for other in comments) == 1)
    return c, data
