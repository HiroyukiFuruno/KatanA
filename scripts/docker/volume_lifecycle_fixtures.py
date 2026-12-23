"""Small real-Docker lifecycle check; touches only katana-issue376-* fixtures."""
import hashlib
from datetime import datetime, timedelta, timezone
import json
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
import unittest
import uuid

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/docker/volume-lifecycle.py"
IMAGE = "alpine:latest"
OWNER_LABEL = "io.katana.owner"
PURPOSE_LABEL = "io.katana.purpose"
RUN_LABEL = "io.katana.run-id"
OWNER = "HiroyukiFuruno/KatanA"
STREAMING_EVIDENCE_SIZE_MB = 24


def docker(*args, check=True):
    return subprocess.run(["docker", *args], capture_output=True, text=True, check=check)
