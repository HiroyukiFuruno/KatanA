from __future__ import annotations

import contextlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
import ast
import observation_status
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
WATCH_PATH = ROOT / "scripts" / "release" / "run-document-host-observation-watch.py"
SPEC = importlib.util.spec_from_file_location("document_host_observation_watch", WATCH_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("watcher module could not be loaded")
WATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(WATCH)


class MarkerCapture(io.StringIO):
    def __init__(self, fsync_count):
        super().__init__()
        self.fsync_count = fsync_count
        self.fsyncs_at_markers = []

    def write(self, value):
        if value.startswith(("HOST_WATCH_READY ", "HOST_WATCH_DONE ")):
            self.fsyncs_at_markers.append(self.fsync_count())
        return super().write(value)


class IsolatedWatchTmp:
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="watch-unit-")
        self.private_tmp = Path(self.temporary.name) / "pr405-resolution"
        self.private_tmp.mkdir()
        self.tmp_patch = patch.object(WATCH, "TMP", self.private_tmp)
        self.tmp_patch.start()
        self.addCleanup(self.tmp_patch.stop)
        self.status_tmp = patch.object(observation_status, 'TMP', self.private_tmp)
        self.status_tmp.start()

    def tearDown(self):
        self.status_tmp.stop()
        self.temporary.cleanup()
