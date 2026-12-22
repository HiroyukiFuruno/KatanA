#!/usr/bin/env python3
"""Serve a fixed localhost control surface for the existing host recorder."""

from __future__ import annotations

import argparse
import builtins
import http.server
import json
from pathlib import Path
import secrets
import sys
import threading
from panel_actions import PanelActions
from panel_baseline import PanelBaseline
from panel_http import PanelHandler, _page, _unique_pairs
from panel_inputs import (
    ACTION_NAMES, FIXTURE_PATH, HTML_INPUT, HTML_SHA256, OPERATION_NAMES, OPERATION_PATH,
    PanelError, RECORDER_PATH, RELEASE, ROOT, TMP, WATCHER_PATH, _bundle_hash, _json, _load,
    _sha, validate_cli_path,
)
from panel_watcher import PanelWatcher


class DocumentHostPanel(PanelBaseline, PanelWatcher, PanelActions):
    """Own a terminal, fixed action sequence and one active watcher worker."""

    def __init__(self, run: Path, office_input: Path, output: Path):
        self.run = validate_cli_path(run, "run directory")
        self.office_input = validate_cli_path(office_input, "Office input")
        self.output = output
        if self.run.parent != ROOT / "tmp" or not self.run.name.startswith("macos-document-host.") or not self.run.is_dir():
            raise PanelError("actual isolated host run required")
        if not self.office_input.is_file():
            raise PanelError("Office input must be a regular file")
        if not output.is_absolute() or not output.parent.resolve().is_relative_to(TMP.resolve()):
            raise PanelError("output directory must be a new child of tmp/pr405-resolution")
        if output.parent.is_symlink() or not output.parent.is_dir() or output.is_symlink() or output.exists():
            raise PanelError("output directory already exists or is unsafe")
        current = TMP
        for part in output.parent.relative_to(TMP).parts:
            current = current / part
            if current.is_symlink():
                raise PanelError("output path contains a symlink")

        sys.path.insert(0, str(RELEASE)) if str(RELEASE) not in sys.path else None
        self.recorder = _load(RECORDER_PATH, "_document_host_panel_recorder")
        self.watcher = _load(WATCHER_PATH, "_document_host_panel_watcher")
        self.operation = _load(OPERATION_PATH, "_document_host_panel_operation")
        self.controller_module = _load(RELEASE / "document_host_controller.py", "_document_host_panel_controller")
        self.transcript = _load(RELEASE / "document_host_transcript.py", "_document_host_panel_transcript")
        self.fixtures = _load(FIXTURE_PATH, "_document_host_panel_fixtures")
        self.recorder.validate_run(self.run)

        self.html_input = HTML_INPUT.resolve(strict=True)
        self.html_sha256 = _sha(self.html_input)
        self.office_sha256 = _sha(self.office_input)
        if self.html_sha256 != self.fixtures.ORIGINAL_HTML_SHA256 or self.html_sha256 != HTML_SHA256:
            raise PanelError("fixed HTML input identity differs")
        if self.office_sha256 not in self.fixtures.SUPPLIED_OFFICE_FIXTURES:
            raise PanelError("Office input is not a supplied original")
        self.office_format = self.fixtures.SUPPLIED_OFFICE_FIXTURES[self.office_sha256]

        self.bundle_path = self.run / "bundle-identity.before.json"
        self.source_path = self.run / "source-identity.before.json"
        self.controller_path = self.run / "controller-identity.before.json"
        self.head_path = self.run / "head.before"
        self.pid_path = self.run / "app.pid"
        self.launch_path = self.run / "launch.json"
        self.settings_path = self.run / "settings.before.json"
        self.run_settings_path = self.run / "run-settings.json"
        self._load_baseline()

        output.mkdir(mode=0o700)
        self.condition = threading.Condition()
        self.action_lock = threading.Lock()
        self.failed = False
        self.failure_code = ""
        self.worker = None
        self.worker_stage = None
        self.worker_done = True
        self.watcher_row = None
        self.watcher_ready = False
        self.watcher_ready_seen = False
        self.watcher_id = None
        self.sequence = [(cycle, kind) for cycle in range(1, 11) for kind in ("html", "office")]
        self.position = -1
        self.phase = "cold"
        self.current_cycle = None
        self.current_kind = None
        self.current_label = None
        self.current_operation = None
        self.panel_id = secrets.token_hex(16)
        self.csrf = secrets.token_urlsafe(32)

def create_server(panel):
    class LoopbackServer(http.server.ThreadingHTTPServer):
        daemon_threads = True

    server = LoopbackServer(("127.0.0.1", 0), PanelHandler)
    server.panel = panel
    server.port = server.server_port
    return server


def parser():
    root = argparse.ArgumentParser(description=__doc__)
    root.add_argument("--run-directory", type=Path, required=True)
    root.add_argument("--office-input", type=Path, required=True)
    root.add_argument("--output-directory", type=Path, required=True)
    return root


def main(argv=None):
    args = parser().parse_args(argv)
    panel = DocumentHostPanel(args.run_directory, args.office_input, args.output_directory)
    # WHY: watcher readiness markers stay available on stderr while stdout remains a single launch record.
    panel.watcher.__dict__["print"] = lambda *args, **kwargs: builtins.print(*args, file=sys.stderr, **kwargs)
    server = create_server(panel)
    print(json.dumps({"url": f"http://127.0.0.1:{server.port}/"}, separators=(",", ":")), flush=True)
    server.serve_forever()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
