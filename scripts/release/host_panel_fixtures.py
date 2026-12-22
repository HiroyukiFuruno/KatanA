from __future__ import annotations

import contextlib
import http.client
import io
import json
from pathlib import Path
import sys
import tempfile
import threading
import unittest
from unittest.mock import Mock, patch

import document_host_control_panel as panel_module


class FakePanel:
    def __init__(self):
        self.csrf = "test-csrf-token"
        self.state = {"id": "panel-test-id", "cycle": 0, "kind": "none", "state": "cold",
                      "operation": None, "actual_watcher_ready": False, "watcher_id": None}
        self.actions = []

    def view(self):
        return dict(self.state)

    def action(self, name):
        self.actions.append(name)
        if name not in panel_module.ACTION_NAMES:
            raise panel_module.PanelError("invalid_action")
        return self.view()
