"""専用の使い捨て領域で、実コンテナの排他と中断からの復旧を確認する。"""

import argparse
import json
import os
import subprocess
import uuid

from docker_cache import COMPOSE, OVERRIDE, ROOT


def docker(*args):
    return subprocess.check_output(["docker", *args], text=True, timeout=60).strip()


def resolved(system, volume, trusted):
    files = ["-f", str(COMPOSE[system])]
    if trusted:
        files.extend(["-f", str(OVERRIDE[system])])
    result = subprocess.check_output(
        ["docker", "compose", *files, "config", "--format", "json"],
        env=os.environ | {"KATANA_DOCKER_CACHE_VOLUME": volume}, timeout=30,
    )
    return next(iter(json.loads(result)["services"].values()))


def command(system, volume, image):
    base = resolved(system, volume, False)
    enabled = resolved(system, volume, True)
    target = "/var/cache/katana-rust"
    mounts = {m["target"]: m["source"] for m in base["volumes"]}
    combined = {m["target"]: m["source"] for m in enabled["volumes"]}
    if target in mounts or combined != {**mounts, target: "dependency-cache"}:
        raise RuntimeError("unexpected cache mount")
    if "RUSTC_WRAPPER" in base["environment"] or base.get("entrypoint"):
        raise RuntimeError("cache enabled by default")
    if base.get("command") != enabled.get("command"):
        raise RuntimeError("compose command changed")
    args = ["-v", f"{ROOT}/scripts/ci:/app/scripts/ci:ro", "-v", f"{volume}:{target}"]
    for key, value in enabled["environment"].items():
        if value is not None:
            args += ["-e", f"{key}={value}"]
    return [*args, "--entrypoint", *enabled["entrypoint"], image, "sh", "-ec"]


def exercise(linux, windows, volume):
    first = command("linux", volume, linux)
    second = command("windows", volume, windows)
    script = 'sccache --show-stats >/dev/null; touch /tmp/ready; exec sleep 120'
    owner = docker("run", "-d", *first, script)
    try:
        docker("exec", owner, "sh", "-ec", "until test -f /tmp/ready; do sleep 0.1; done")
        docker("run", "--rm", *second,
               'test -z "${RUSTC_WRAPPER:-}${SCCACHE_DIR:-}${SCCACHE_SERVER_UDS:-}"')
        docker("exec", owner, "sh", "-ec", "test -f /tmp/ready; ! flock -n /var/cache/katana-rust/.lock true")
        docker("kill", "--signal=KILL", owner)
        if docker("wait", owner) != "137":
            raise RuntimeError("owner was not interrupted")
    finally:
        docker("rm", "-f", owner)
    for args in (second, first):
        docker("run", "--rm", *args,
               'test -S "$SCCACHE_SERVER_UDS"; sccache --show-stats >/dev/null')
    print("PASS: default, compose mounts, contention, interruption, Windows and Linux recovery")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--linux", required=True)
    parser.add_argument("--windows", required=True)
    options = parser.parse_args()
    name = "katana-deps-test-" + uuid.uuid4().hex
    docker("volume", "create", name)
    try:
        exercise(options.linux, options.windows, name)
    finally:
        docker("volume", "rm", name)
