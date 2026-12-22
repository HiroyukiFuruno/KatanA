import json
import os
from contextlib import nullcontext
from pathlib import Path
import queue
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
import zipfile

from cargo_target_lease import target_lease
from test_cargo_clean_guard import run_clean_guard


ROOT = Path(__file__).resolve().parents[2]
INITIALIZER = ROOT / "scripts/ci/cargo_target_init.py"
SIGNATURE = b"Signature: 8a477f597d28d172789f06886806bc55"

def copy_lease(destination):
    for name in ("cargo_target_lease.py", "cargo_lease_paths.py", "cargo_process_group.py"):
        shutil.copyfile(INITIALIZER.with_name(name), destination.with_name(name))
