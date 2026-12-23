from __future__ import annotations

from host_panel_fixtures import json


class ReadyRaceUnitStatus:
    def __init__(self, path, _log, stage, _run, label):
        self.path = path
        self.row = {"watch_id": "unit-ready-race", "stage": stage, "label": label}
        self.write("preparing", False)

    def write(self, state, ready, **details):
        self.row.update(state=state, watcher_ready=ready, **details)
        self.path.write_text(json.dumps(self.row), encoding="utf-8")

    def close(self):
        return
