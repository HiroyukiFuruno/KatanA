"""実OSの短命fixtureと単体境界でcollector終了競合を検査する。native受入ではない。"""

from contextlib import closing, contextmanager
import errno
import importlib.util
import json
import os
from pathlib import Path
import platform
import select
import signal
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import document_host_processes as processes
import process_memory_sampler as sampler
from document_host_io import HostEvidenceError


HERE = Path(__file__).resolve().parent
WORK = Path(os.environ.get("KATANA_OBSERVER_TEST_ROOT", HERE.parents[1] / "tmp"))
COLLECTOR = HERE / "collect-document-host-memory.py"
APP = r'''
import json, os, subprocess, sys
from pathlib import Path
run = Path(sys.argv[1])
child = None
if sys.argv[2] == "child":
    child = subprocess.Popen([sys.executable, "-B", "-c", "import threading; threading.Event().wait()"],
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
(run / "heartbeat.txt").write_text("first-frame\nframe=1\n", encoding="utf-8")
receipt = {"schema":"katana-completed-frame-resource-receipt-v1", "pid":os.getpid(),
           "run_id":run.name, "seq":1,
           "host":dict.fromkeys(("previews","html_surfaces","document_surfaces","frames","textures","cache_entries"),0),
           "kdv":dict.fromkeys(("live_document_sessions","live_spreadsheet_workers","live_worker_workspaces",
           "retained_artifact_bytes","cached_page_count","cached_page_bytes","cached_spreadsheet_cell_count",
           "cached_spreadsheet_cell_bytes"),0), "document_workers_live":0,
           "document_surfaces":[], "html_observations":[]}
(run / "resource-receipts" / "latest.json").write_text(json.dumps(receipt)+"\n", encoding="utf-8")
print(child.pid if child else 0, flush=True)
raise SystemExit(int(sys.stdin.readline()))
'''
