from __future__ import annotations

from panel_inputs import ACTION_NAMES, PanelError


class PanelActions:
    def _advance_case(self):
        self.position += 1
        self.current_operation = None
        self.watcher_row = None
        self.watcher_ready = False
        self.watcher_id = None
        if self.position >= len(self.sequence):
            return False
        self.current_cycle, self.current_kind = self.sequence[self.position]
        self.current_label = self.recorder.validate_label(self.panel_id[:12], self.current_cycle,
                                                          self.current_kind)
        self.phase = "open"
        return True

    def _requires_operation(self):
        return ((self.current_kind == "html" and self.current_cycle in (1, 2))
                or (self.current_kind == "office" and self.current_cycle == 1))

    def _choose_operation(self):
        if self.current_kind == "html":
            return {1: "scroll", 2: "reload"}.get(self.current_cycle)
        if self.current_cycle != 1:
            return None
        label = self.current_label
        receipt_mod = self.recorder.module("_host_panel_operation_receipt", "document_host_observation.py")
        item = receipt_mod.receipt(self.recorder.read(self.run / (label + "-open.receipt.json")),
                                   self.run.name, self._pid)
        observations = item.get("document_observations")
        if not isinstance(observations, list) or len(observations) != 1:
            raise PanelError("case_failed")
        frame = observations[0].get("frame")
        if not isinstance(frame, dict):
            raise PanelError("case_failed")
        if frame.get("item_count") == 1:
            return "single_item"
        return {"docx": "page", "xlsx": "sheet", "pptx": "slide"}[self.office_format]

    def _capture_operation(self, phase):
        self._verify_invariants()
        self.operation.capture(self.run, self.current_label, self.current_operation, phase)

    def action(self, name):
        with self.action_lock:
            try:
                return self._action(name)
            except PanelError as error:
                if str(error) == "case_failed":
                    with self.condition:
                        self._fail_locked()
                raise
            except (OSError, ValueError, RuntimeError, KeyError, TypeError, IndexError):
                with self.condition:
                    self._fail_locked()
                raise PanelError("case_failed") from None

    def _action(self, name):
        if name not in ACTION_NAMES:
            raise PanelError("invalid_action")
        if name == "status":
            if self.worker is not None:
                self._wait_worker()
            return self.view()
        if name == "cold":
            self._ensure_phase("cold")
            self.recorder.observe_cold(self.run)
            self.position = 0
            self.current_cycle, self.current_kind = self.sequence[0]
            self.current_label = self.recorder.validate_label(self.panel_id[:12], self.current_cycle,
                                                              self.current_kind)
            self.phase = "open"
        elif name == "open":
            if self.phase == "finished":
                if not self._advance_case():
                    raise PanelError("action_not_available")
            self._ensure_phase("open")
            self.worker_stage = "open"
            self.phase = "native_open"
            completed = self._start_watch("open")
            if completed:
                self._wait_worker()
        elif name == "operation-before":
            if self.phase == "native_open":
                self._wait_worker()
                if self.current_operation is not None:
                    self._capture_operation("before")
                    self.phase = "operation_after"
                else:
                    self.phase = "close"
            elif self.phase == "operation_before":
                if self.current_operation is None:
                    self.phase = "close"
                else:
                    self._capture_operation("before")
                    self.phase = "operation_after"
            else:
                raise PanelError("action_not_available")
        elif name == "operation-after":
            self._ensure_phase("operation_after")
            self._capture_operation("after")
            self.phase = "close"
        elif name == "close":
            if self.phase == "native_open":
                self._wait_worker()
                if self.current_operation:
                    raise PanelError("action_not_available")
            elif self.phase not in {"close", "native_open"}:
                raise PanelError("action_not_available")
            self._ensure_phase("close")
            self.worker_stage = "close"
            self.phase = "native_close"
            completed = self._start_watch("close")
            if completed:
                self._wait_worker()
        elif name == "quit-start":
            if self.phase == "finished" and self.position == len(self.sequence) - 1:
                self.phase = "quit_start"
            self._ensure_phase("quit_start")
            self.recorder.observe_quit_start(self.run)
            self.phase = "done"
        else:
            raise PanelError("action_not_available")
        return self.view()
