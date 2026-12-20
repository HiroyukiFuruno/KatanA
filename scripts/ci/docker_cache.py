#!/usr/bin/env python3
"""trusted依存cacheを明示したplatform Docker検証を実行する。"""

from __future__ import annotations

import os
from pathlib import Path
import re
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
COMPOSE = {
    "linux": ROOT / "platforms/linux/ci/compose.yml",
    "windows": ROOT / "platforms/windows/ci/compose.yml",
}
OVERRIDE = {
    "linux": ROOT / "platforms/linux/ci/compose.cache.yml",
    "windows": ROOT / "platforms/windows/ci/compose.cache.yml",
}
IDENTITY = re.compile(r"(?:aarch64|x86_64)-[0-9]+")
SAFE_SIZE = re.compile(r"^[1-9][0-9]*[MG]$")


def git_output(*args: str) -> str:
    return subprocess.check_output(["git", "-C", str(ROOT), *args], text=True).strip()


def require_trusted_checkout() -> None:
    branch = git_output("symbolic-ref", "--quiet", "--short", "HEAD")
    if not branch.startswith("release/"):
        raise SystemExit("trusted Docker cache requires a release/* branch")
    if git_output("status", "--porcelain", "--untracked-files=all"):
        raise SystemExit("trusted Docker cache requires a clean checkout")


def compose_command(platform_name: str, arguments: list[str]) -> tuple[list[str], dict[str, str]]:
    if platform_name not in COMPOSE:
        raise SystemExit(f"platform must be linux or windows: {platform_name}")
    environment = os.environ.copy()
    mode = environment.get("KATANA_DOCKER_CACHE_MODE", "disabled")
    command = ["docker", "compose", "-f", str(COMPOSE[platform_name])]
    if mode == "trusted":
        if environment.get("KATANA_DOCKER_CACHE_TRUSTED") != "1":
            raise SystemExit("trusted Docker cache requires KATANA_DOCKER_CACHE_TRUSTED=1")
        for name in ("CI", "GITHUB_ACTIONS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
                     "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"):
            if environment.get(name):
                raise SystemExit(f"trusted Docker cache rejects {name}")
        require_trusted_checkout()
        size = environment.get("KATANA_DOCKER_CACHE_SIZE", "64M")
        if not SAFE_SIZE.fullmatch(size):
            raise SystemExit("cache size is invalid")
        if any(name in environment for name in (
                "KATANA_DOCKER_CACHE_ARCH", "KATANA_DOCKER_CACHE_NAMESPACE",
                "KATANA_DOCKER_CACHE_VOLUME")):
            raise SystemExit("cache identity is derived from the container")
        environment["KATANA_DOCKER_CACHE_SIZE"] = size
        command.extend(["-f", str(OVERRIDE[platform_name])])
    elif mode != "disabled":
        raise SystemExit("KATANA_DOCKER_CACHE_MODE must be disabled or trusted")
    command.extend(["run", "--rm", *arguments])
    return command, environment


def cache_volume(system: str, environment: dict[str, str]) -> str:
    service = {"linux": "ubuntu-test", "windows": "windows-test"}[system]
    # 共有する領域の名前はホストではなく実際のコンテナの CPU と UID で固定する。
    base = ["docker", "compose", "-f", str(COMPOSE[system])]
    subprocess.run([*base, "build", service], check=True, cwd=ROOT, env=environment)
    probe = [*base, "run", "--rm",
             "--no-deps", "-T", "--entrypoint", "sh", service,
             "-ec", 'test "$(uname -s)" = Linux; echo "$(uname -m)-$(id -u)"']
    identity = subprocess.check_output(probe, cwd=ROOT, env=environment, text=True).strip()
    if not IDENTITY.fullmatch(identity):
        raise SystemExit("unknown Linux cache identity")
    volume = "katana-rust-deps-v1-" + identity
    subprocess.run(["docker", "volume", "create", volume], check=True, env=environment,
                   stdout=subprocess.DEVNULL)
    return volume


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        raise SystemExit("usage: docker_cache.py {linux|windows} [docker compose run arguments]")
    arguments = argv[1:]
    if arguments[:1] == ["--"]:
        arguments = arguments[1:]
    command, environment = compose_command(argv[0], arguments)
    if environment.get("KATANA_DOCKER_CACHE_MODE") == "trusted":
        environment["KATANA_DOCKER_CACHE_VOLUME"] = cache_volume(argv[0], environment)
    return subprocess.run(command, cwd=ROOT, env=environment, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
