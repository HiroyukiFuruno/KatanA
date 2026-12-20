"""キャッシュ回収のテストで使う独立した Cargo プロジェクト。"""

import os
from pathlib import Path
import subprocess
import time


def create_crate(root):
    (root / "src").mkdir()
    (root / "Cargo.toml").write_text(
        '[package]\nname = "sweep-guard-probe"\nversion = "0.1.0"\nedition = "2024"\n'
    )
    (root / "Cargo.lock").write_text(
        'version = 4\n\n[[package]]\nname = "sweep-guard-probe"\nversion = "0.1.0"\n'
    )
    (root / "src" / "lib.rs").write_text("pub fn ready() -> bool { true }\n")
    (root / "build.rs").write_text(
        "use std::{env, fs, thread, time::Duration};\n"
        "fn main() {\n"
        "  let barrier = std::path::PathBuf::from(env::var_os(\"CARGO_SYNC_BARRIER\").unwrap());\n"
        "  let output = std::path::PathBuf::from(env::var_os(\"OUT_DIR\").unwrap()).join(\"active-probe\");\n"
        "  fs::write(&output, b\"active build\").unwrap();\n"
        "  fs::write(barrier.join(\"entering\"), output.to_string_lossy().as_bytes()).unwrap();\n"
        "  fs::rename(barrier.join(\"entering\"), barrier.join(\"entered\")).unwrap();\n"
        "  while !barrier.join(\"release\").exists() {\n"
        "    assert!(barrier.is_dir());\n"
        "    thread::sleep(Duration::from_millis(10));\n"
        "  }\n"
        "}\n"
    )
    return root / "Cargo.toml"


def build_environment(root):
    barrier = root / "barrier"
    environment = os.environ.copy()
    environment.update(
        CARGO_TARGET_DIR=str(root / "target"),
        CARGO_BUILD_BUILD_DIR=str(root / "target"),
        CARGO_SYNC_BARRIER=str(barrier),
        CARGO_NET_OFFLINE="true",
    )
    return root / "target", barrier, environment


def create_target_triple_profiles(target):
    for profile in ("debug", "release"):
        (target / "x86_64-unknown-linux-gnu" / profile / ".fingerprint").mkdir(parents=True)


def launch_build(manifest, environment):
    return subprocess.Popen(
        ["cargo", "build", "--manifest-path", str(manifest)],
        env=environment,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )


def build_release(manifest, environment):
    return subprocess.run(
        ["cargo", "build", "--release", "--manifest-path", str(manifest)],
        env=environment,
        capture_output=True,
        text=True,
        timeout=60,
    )


def wait_for_barrier(marker, process):
    deadline = time.monotonic() + 60
    while not marker.exists():
        if process.poll() is not None:
            output, _ = process.communicate()
            raise AssertionError(f"build exited before barrier: {output}")
        if time.monotonic() >= deadline:
            raise AssertionError("build script did not reach barrier")
        time.sleep(0.01)


def finally_release(process, barrier):
    if barrier.exists():
        (barrier / "release").touch()
    if process.poll() is None:
        try:
            process.communicate(timeout=15)
        except subprocess.TimeoutExpired:
            process.terminate()
            process.communicate(timeout=15)
            raise
