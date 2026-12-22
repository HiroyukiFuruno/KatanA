from __future__ import annotations

import json
import sys
import threading
from types import SimpleNamespace
from panel_inputs import OPERATION_NAMES, PanelError


class PanelWatcher:
    def _view(self):
        cycle = self.current_cycle
        kind = self.current_kind
        if self.phase == "cold":
            cycle, kind = 0, "none"
        elif self.phase == "done":
            cycle, kind = 10, "office"
        elif cycle is None:
            cycle, kind = (self.sequence[self.position + 1] if self.position + 1 < len(self.sequence)
                           else (10, "office"))
        actual = self.watcher_row.get("state") if isinstance(self.watcher_row, dict) else None
        state = self.phase if actual is None else self.phase + "/" + actual
        operation = self.current_operation if self.current_operation in OPERATION_NAMES else None
        return {"id": self.panel_id, "cycle": cycle, "kind": kind, "state": state,
                "operation": operation,
                "actual_watcher_ready": self.watcher_ready, "watcher_id": self.watcher_id}

    def view(self):
        with self.condition:
            return self._view()

    def notify_status(self, row):
        with self.condition:
            if (row.get("stage"), row.get("label")) != (self.worker_stage, self.current_label):
                self._fail_locked()
                return
            self.watcher_row = row
            self.watcher_ready = bool(row.get("watcher_ready"))
            if self.watcher_ready:
                self.watcher_ready_seen = True
            self.watcher_id = row.get("watch_id")
            if row.get("state") == "failed":
                self._fail_locked()
            self.condition.notify_all()

    def _fail_locked(self):
        self.failed = True
        self.failure_code = "case_failed"
        self.phase = "failed"
        self.watcher_ready = False
        self.condition.notify_all()

    def _ensure_phase(self, expected):
        if self.failed:
            raise PanelError("case_failed")
        if self.phase != expected:
            raise PanelError("action_not_available")
        self._verify_invariants()

    def _stage_args(self, stage):
        cycle, kind = self.current_cycle, self.current_kind
        label = self.current_label
        common = {"run_directory": self.run, "prefix": self.panel_id[:12], "cycle": cycle,
                  "kind": kind, "status_file": self.output / f"{label}-{stage}.status.json",
                  "log_file": self.output / f"{label}-{stage}.log"}
        if stage == "open":
            common["input"] = self.html_input if kind == "html" else self.office_input
        else:
            common["sample_timeout_seconds"] = 300.0
        return SimpleNamespace(**common)

    def _worker_status(self, stage, label):
        panel = self
        watcher = self.watcher

        class PanelStatus(watcher.Status):
            def write(self, state, ready, **details):
                super().write(state, ready, **details)
                row = json.loads(self.path.read_text(encoding="utf-8"))
                panel.notify_status(row)

        args = self._stage_args(stage)
        status = None
        try:
            status = PanelStatus(args.status_file, args.log_file, stage, self.run, label)
            if stage == "open":
                watcher.open_stage(args, self.recorder, status, label)
            else:
                watcher.close_stage(args, self.recorder, status, label)
        except Exception as error:
            diagnostic = f"{type(error).__name__}: {error}"
            print("ERROR: document-host watcher: " + diagnostic, file=sys.stderr, flush=True)
            if status is not None:
                try:
                    status.write("failed", False, error_type=type(error).__name__, error=diagnostic[:2048])
                except Exception as status_error:
                    print("ERROR: document-host failure status: "
                          + f"{type(status_error).__name__}: {status_error}", file=sys.stderr, flush=True)
            with self.condition:
                self._fail_locked()
        finally:
            if status is not None:
                try:
                    status.close()
                except Exception as close_error:
                    print("ERROR: document-host status close: "
                          + f"{type(close_error).__name__}: {close_error}", file=sys.stderr, flush=True)
                    with self.condition:
                        self._fail_locked()
            with self.condition:
                self.worker_done = True
                self.condition.notify_all()

    def _start_watch(self, stage):
        label = self.current_label
        self.worker_stage = stage
        self.worker_done = False
        self.watcher_ready = False
        self.watcher_ready_seen = False
        self.watcher_id = None
        self.watcher_row = None
        self.worker = threading.Thread(target=self._worker_status, args=(stage, label), daemon=True)
        self.worker.start()
        with self.condition:
            while not self.watcher_ready_seen and not self.failed and not self.worker_done:
                self.condition.wait()
            if self.failed or not self.watcher_ready_seen:
                self._fail_locked()
                raise PanelError("case_failed")
            return self.worker_done

    def _wait_worker(self):
        with self.condition:
            while not self.worker_done and not self.failed:
                self.condition.wait()
            if self.failed:
                raise PanelError("case_failed")
            if self.worker_stage == "open":
                self.current_operation = self._choose_operation() if self._requires_operation() else None
                self.phase = "operation_before" if self._requires_operation() else "close"
            elif self.worker_stage == "close":
                self.phase = "finished"
            self.worker_stage = None
