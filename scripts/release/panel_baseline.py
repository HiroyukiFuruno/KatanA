from __future__ import annotations

from panel_inputs import PanelError, ROOT, _bundle_hash, _json, _sha


class PanelBaseline:
    def _load_baseline(self):
        self.source = _json(self.source_path)
        self.controller = _json(self.controller_path)
        self.bundle = _json(self.bundle_path)
        if self.bundle.get("provenance") != self.source:
            raise PanelError("before source and bundle identity differ")
        if self.bundle.get("controller") != self.controller:
            raise PanelError("before controller and bundle identity differ")
        binding = self.controller_module.verify_binding(ROOT, self.source, self.controller)
        if not isinstance(binding, dict):
            raise PanelError("published controller binding is invalid")
        if self.head_path.is_symlink() or not self.head_path.is_file():
            raise PanelError("actual before HEAD snapshot missing")
        head = self.head_path.read_text(encoding="utf-8").strip()
        if head != self.controller.get("controller_commit"):
            raise PanelError("actual before HEAD differs from controller")
        launch = _json(self.launch_path)
        architecture = "arm64" if self.bundle.get("target") == "macos-arm64" else "x86_64"
        if self.bundle.get("target") not in {"macos-arm64", "macos-x86_64"} \
                or launch.get("argv") != ["/usr/bin/arch", "-" + architecture, self.bundle.get("main_path")] \
                or launch.get("target") != self.bundle.get("target"):
            raise PanelError("actual launch identity differs from before bundle")
        _bundle_hash(self.bundle["main_path"], self.bundle["main_sha256"])
        _bundle_hash(self.bundle["worker_path"], self.bundle["sidecar_sha256"])
        settings = _json(self.run_settings_path)
        self.transcript.settings(settings)
        self._baseline_hashes = {
            path: _sha(path) for path in (self.bundle_path, self.source_path, self.controller_path,
                                           self.head_path, self.pid_path, self.launch_path,
                                           self.settings_path, self.run_settings_path)
        }
        self._settings = settings
        self._pid, self._identity = self.recorder.run_identity(self.run)
        if self._identity.get("executable") != self.bundle.get("main_path"):
            raise PanelError("actual process differs from published main binary")
        self._verify_invariants()

    def _verify_invariants(self):
        for path, expected in self._baseline_hashes.items():
            if path.is_symlink() or not path.is_file() or _sha(path) != expected:
                raise PanelError("before identity snapshot changed")
        if _json(self.bundle_path) != self.bundle or _json(self.source_path) != self.source \
                or _json(self.controller_path) != self.controller:
            raise PanelError("before identity snapshot changed")
        identity_pid, identity = self.recorder.run_identity(self.run)
        if identity_pid != self._pid or identity != self._identity:
            raise PanelError("actual process PID/start identity changed")
        if identity.get("executable") != self.bundle.get("main_path"):
            raise PanelError("actual process executable changed")
        _bundle_hash(self.bundle["main_path"], self.bundle["main_sha256"])
        _bundle_hash(self.bundle["worker_path"], self.bundle["sidecar_sha256"])
        if _sha(self.office_input) != self.office_sha256 or _sha(self.html_input) != self.html_sha256:
            raise PanelError("fixed input bytes changed")
