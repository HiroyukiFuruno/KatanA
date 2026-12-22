import os
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/ci"))
from windows_target_cache_identity import (MAX_VERSION_BYTES, _cache_key, _source_stable, _version,
                                           build_cache_key, cache_identity)
from native_test_run_identity import source_identity


def _fixture() -> tuple[tempfile.TemporaryDirectory, Path]:
    temporary = tempfile.TemporaryDirectory()
    root = Path(temporary.name)
    (root / "scripts/screenshot").mkdir(parents=True)
    (root / "Cargo.lock").write_text("lock-a\n", encoding="utf-8")
    (root / "scripts/screenshot/Cargo.lock").write_text("lock-b\n", encoding="utf-8")
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "config", "user.email", "cache@example.invalid"], cwd=root, check=True)
    subprocess.run(["git", "config", "user.name", "cache-test"], cwd=root, check=True)
    subprocess.run(["git", "add", "."], cwd=root, check=True)
    subprocess.run(["git", "-c", "commit.gpgsign=false", "commit", "-qm", "fixture"],
                   cwd=root, check=True)
    return temporary, root


def _environment(root: Path) -> dict[str, str]:
    environment = {"PATH": os.environ["PATH"], "CARGO_BUILD_TARGET": "x86_64-pc-windows-msvc",
                   "RUSTFLAGS": "-D warnings", "CARGO_TARGET_DIR": str(root / "target"),
                   "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0"}
    for key in ("SYSTEMROOT", "USERPROFILE", "HOME", "TEMP", "TMP"):
        if key in os.environ:
            environment[key] = os.environ[key]
    return environment


def _commit(root: Path, message: str) -> None:
    subprocess.run(["git", "add", "."], cwd=root, check=True)
    subprocess.run(["git", "commit", "-qm", message], cwd=root, check=True)
