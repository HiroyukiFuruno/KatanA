"""Linux で照合した場合に限り GitHub の実行環境を決める。"""
import json
import os
from pathlib import Path
import subprocess

from binding import REPO
from github import context, current_evidence, git
from receipt import canonical, digest, require


def validate():
    require(os.environ["GITHUB_REPOSITORY"] == REPO)
    require(os.environ["GITHUB_SHA"] == git("rev-parse", "HEAD"))
    require(os.environ["RUNNER_OS"] == "Linux")
    event = os.environ["GITHUB_EVENT_NAME"]
    target = context(event, json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_bytes()))
    print(f"Checking PR {target['pr']}, head {target['head']}, tree {target['tree']}, plan {target['plan']}")
    key, data = current_evidence(target)
    print(f"Arm64 counts {data['measured']['workspace']['passed']} workspace, "
          f"{data['measured']['coverage']['passed']} coverage, "
          f"{data['measured']['harness']['passed']} harness. Inventory {data['measured']['inventory']}")
    return target, key, digest(canonical(data).encode())


def main():
    required = os.getenv("EXPECTED_MAC_PROOF")
    try:
        target, key, fingerprint = validate()
    except (OSError, KeyError, ValueError, TypeError, subprocess.SubprocessError,
            AttributeError, RecursionError, OverflowError) as error:
        if required:
            raise SystemExit("macOS evidence unavailable during revalidation")
        print(f"No unique valid owner receipt for this revision ({type(error).__name__}). "
              "Run all native macOS checks.")
        return
    proof = f"{key}-{fingerprint}"
    if required and required != proof:
        raise SystemExit("macOS evidence changed after runner selection")
    summary = (f"Apple Silicon evidence [{key}](https://github.com/{REPO}/pull/{target['pr']}"
               f"#issuecomment-{key}) verified for {target['head']} (tree {target['tree']}). "
               f"Plan {target['plan']}. Receipt {fingerprint}.")
    print(summary)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as stream:
        print(summary, file=stream)
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as stream:
        stream.write(f"proof={proof}\n")


if __name__ == "__main__":
    main()
