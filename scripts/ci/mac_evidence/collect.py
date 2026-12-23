"""Draft の検査を実行し、明示指定時に公開用の要約だけを提出する。"""
import argparse
import os
from pathlib import Path
from tempfile import mkdtemp
import time

from execute import execute
from github import git, identify, master, publish
from measure import collect_metrics, platform_record
from receipt import canonical, check_data, require


def collect(number, submit):
    tools = platform_record()
    base, head = master(), git("rev-parse", "HEAD")
    expected = identify("collect", number, base, head)
    root = Path("tmp/mac-evidence")
    root.mkdir(mode=0o700, exist_ok=True, parents=True)
    require(root.resolve() == Path.cwd() / root)
    directory = Path(mkdtemp(dir=root, prefix=head[:10] + "-")).resolve()
    print("Local log directory", directory, flush=True)
    start = int(time.time())
    results = execute(directory)
    payload = dict(target=expected, tools=tools, results=results, measured=collect_metrics(directory),
                   start=start, end=int(time.time()))
    check_data(payload, expected, int(time.time()))
    require(platform_record() == tools and identify("collect", number, base, head) == expected)
    (directory / "report.json").write_text(canonical(payload) + "\n")
    if submit:
        publish(payload)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("pr", type=int)
    parser.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    os.umask(0o077)
    collect(args.pr, args.publish)
