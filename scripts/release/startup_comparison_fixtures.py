import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/release/prepare-windows-startup-comparison.py"
WORKFLOW = ROOT / ".github/workflows/build-and-release.yml"
EXPECTED_BLOCK_SHA = "f4a7e1010e974d03171d5d5ba4b046da701328c98fc5670d08559afeaac4b852"


def load_helper():
    spec = importlib.util.spec_from_file_location("windows_startup_comparison", SCRIPT)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def isolated_git_environment() -> dict[str, str]:
    environment = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    environment.update({"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull})
    return environment


def git(root: Path, *arguments: str) -> str:
    result = subprocess.run(["git", "-C", str(root), *arguments], check=True, capture_output=True,
                            text=True, env=isolated_git_environment())
    return result.stdout.strip()
