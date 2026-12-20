#!/usr/bin/env python3
"""実 Docker 内で依存だけを再利用する。既存の volume と target は使わない。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import uuid

ROOT = Path(__file__).resolve().parents[2]
MOUNT = "/var/cache/katana-rust"
PREFIX = "katana-docker-check-" + uuid.uuid4().hex[:12]
MANIFEST = """[package]
name = "cache-probe"
version = "0.1.0"
edition = "2024"

[dependencies]
regex = "1"
serde_json = "1"
syn = { version = "2", features = ["full"] }
tokio = { version = "1", features = ["rt", "sync"] }
"""
SOURCE = """pub fn probe() -> bool {
    regex::Regex::new("a").expect("literal").is_match("a")
}
"""


class Probe:
    def __init__(self, args, work):
        self.args = args
        self.work = work
        self.volumes = set()
        self.results = []
        self.args.output.mkdir(parents=True, exist_ok=False)
        (work / "src").mkdir()
        (work / "src/lib.rs").write_text(SOURCE)
        (work / "Cargo.toml").write_text(MANIFEST)

    def volume(self, name):
        full = f"{PREFIX}-{name}"
        if full not in self.volumes:
            subprocess.run(["docker", "volume", "create", full], check=True)
            self.volumes.add(full)
        return full

    def invocation(self, image, size=None):
        args = ["docker", "run", "--rm", "-w", "/app",
                "-v", f"{self.work}:/app", "-v", f"{ROOT}/scripts/ci:/app/scripts/ci:ro",
                "-v", f"{self.volume('registry')}:/usr/local/cargo/registry",
                "-v", f"{self.volume('xwin')}:/root/.cache/cargo-xwin",
                "-e", "CARGO_INCREMENTAL=0", "-e", "CARGO_PROFILE_DEV_DEBUG=0",
                "-e", "CARGO_TARGET_DIR=/tmp/fresh-target"]
        if size:
            args += ["-v", f"{self.volume(size.lower())}:{MOUNT}",
                     "-e", "KATANA_DOCKER_CACHE_TRUSTED=1", "-e", "KATANA_DOCKER_CACHE_MODE=trusted",
                     "-e", "WORKSPACE_REGISTRY_SRC=/usr/local/cargo/registry/src",
                     "-e", f"SCCACHE_DIR={MOUNT}/objects", "-e", f"SCCACHE_CACHE_SIZE={size}",
                     "-e", "RUSTC_WRAPPER=/app/scripts/ci/docker_cache_wrapper.sh",
                     "--entrypoint", "/app/scripts/ci/docker_cache_lock.sh"]
        return [*args, image, "sh", "-ec"]

    def run(self, label, args, script):
        start = time.monotonic()
        path = self.args.output / f"{label}.log"
        with path.open("w") as log:
            result = subprocess.run([*args, script], stdout=log, stderr=subprocess.STDOUT)
        duration = round(time.monotonic() - start, 3)
        if result.returncode:
            raise RuntimeError(f"{label} exit {result.returncode}, see {path}")
        return duration, path.read_text()

    def case(self, label, size=None, *, windows=False, flags=""):
        image = self.args.windows if windows else self.args.linux
        args = self.invocation(image, size)
        target = "xwin check --target x86_64-pc-windows-msvc" if windows else "build"
        script = f"""test ! -e "$CARGO_TARGET_DIR"
rustc -Vv
sha256sum Cargo.toml Cargo.lock src/lib.rs
export RUSTFLAGS='{flags}'
cargo {target} --locked -j 2 --lib
"""
        if size:
            script += """
sccache --show-stats --stats-format=json
echo
du -sk "$SCCACHE_DIR"
find "$SCCACHE_DIR" -type f -printf 'object %P\\n'
"""
        seconds, log = self.run(label, args, script)
        row = dict(label=label, seconds=seconds, size=size)
        if size:
            stats = json.loads(next(s for s in log.splitlines() if s.startswith('{"stats"')))["stats"]
            for key in ("cache_hits", "cache_misses"):
                row[key] = sum(stats[key]["counts"].values())
            row["kib"] = int(next(s.split()[0] for s in log.splitlines() if s.endswith("/objects")))
            objects = {s for s in log.splitlines() if s.startswith("object ")}
            row["objects"] = len(objects)
            row["removed"] = len(self.previous.get(size, set()) - objects)
            self.previous[size] = objects
        self.results.append(row)
        (self.args.output / "summary.json").write_text(json.dumps(self.results, indent=2))
        print(row, flush=True)
        return row

    def check(self):
        self.previous = {}
        self.run("prepare", self.invocation(self.args.linux), "cargo generate-lockfile && cargo fetch --locked")
        lock = self.work / "Cargo.lock"
        data = lock.read_bytes()
        (self.args.output / "Cargo.lock").write_bytes(data)
        self.case("disabled")
        for size in ("8M", "64M", "512M"):
            cold = self.case(size + "-cold", size)
            warm = self.case(size + "-warm", size)
            if cold["cache_hits"] or not cold["cache_misses"]:
                raise RuntimeError("cold registry misses required")
            if size == "512M" and (warm["cache_misses"] or not warm["cache_hits"]):
                raise RuntimeError("warm cache did not retain all eligible compiles")
        changed = self.case("changed", "512M", flags="-C opt-level=1")
        if not changed["cache_misses"]:
            raise RuntimeError("changed flags reused all objects")
        first = self.case("windows-cold", "512M", windows=True)
        again = self.case("windows-warm", "512M", windows=True)
        if first["cache_hits"] or not first["cache_misses"]:
            raise RuntimeError("Windows must not reuse Linux target objects")
        if again["cache_misses"] or not again["cache_hits"]:
            raise RuntimeError("Windows cache did not retain eligible compiles")
        if lock.read_bytes() != data:
            raise RuntimeError("lockfile changed")
        print("lock", hashlib.sha256(data).hexdigest())

    def close(self):
        for volume in sorted(self.volumes):
            subprocess.run(["docker", "volume", "rm", volume], check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--linux", required=True)
    parser.add_argument("--windows", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir=os.environ["KATANA_SCRATCH_DIR"]) as work:
        probe = Probe(args, Path(work))
        try:
            probe.check()
        finally:
            probe.close()


if __name__ == "__main__":
    main()
