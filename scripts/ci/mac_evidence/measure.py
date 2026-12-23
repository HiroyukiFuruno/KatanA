"""ローカル実行の結果から公開可能な集計値とダイジェストを取り出す。"""
import json
from pathlib import Path
import platform
import re
import subprocess

from receipt import check_platform, digest, require


def tool(*args):
    text = subprocess.check_output(["rtk", "proxy", *args], text=True, timeout=45)
    return re.search(r"\d+\.\d+\.\d+", text)[0]


def platform_record():
    require(platform.system() == "Darwin")
    tools = {
        "arch": platform.machine(), "system": platform.mac_ver()[0],
        "python": platform.python_version(), "just": tool("just", "--version"),
        "rust": tool("rustc", "+stable", "--version"), "coverage": tool("rustc", "+1.99.1", "--version"),
        "llvm": tool("cargo", "llvm-cov", "--version"), "sweep": tool("cargo", "sweep", "--version"),
    }
    check_platform(tools)
    return tools


def summary(output):
    matches = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", output)
    require(matches and "test result: FAILED" not in output)
    return dict(zip(("passed", "failed", "ignored"), [sum(map(int, x)) for x in zip(*matches)]))


def log_text(path):
    return re.sub(r"\x1b\[[0-9;]*[a-zA-Z]", "", path.read_text(encoding="utf8", errors="replace"))


def frames(output, log):
    capture = sorted(output.glob("*.png"))
    require(len(capture) == 13 and "completed step 38/38" in log and "[katana-screenshot] done" in log)
    require(len(re.findall(r"changed pixels: [1-9]\d*", log)) == 4)
    require(all(p.is_file() and not p.is_symlink() and p.stat().st_size > 0 for p in capture))
    return [digest(p.read_bytes()) for p in capture]


def collect_metrics(directory: Path):
    result = {name: summary(log_text(directory / (name + ".log")))
              for name in ("workspace", "coverage", "harness")}
    coverage = log_text(directory / "coverage.log")
    require("strict document surface coverage is 100% with 0 uncovered lines" in coverage)
    require("Coverage gate passed" in coverage)
    report = (directory / "inventory/comparison.json").read_bytes()
    comparison = json.loads(report)
    require(comparison["selection_comparison_available"] is True)
    require(len(comparison["coverage_phase_candidates"]) == 4 and comparison["common_candidates"])
    require(len(comparison["coverage_phase_overlaps"]) == 6)
    require(all(item["intersection_count"] == 0 for item in comparison["coverage_phase_overlaps"]))
    return dict(result, document="100%", inventory=digest(report),
                frames=frames(directory / "frames", log_text(directory / "acceptance.log")))
