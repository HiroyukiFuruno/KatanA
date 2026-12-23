from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, Path, SimpleNamespace, errno, patch, processes


class MemoryProbeCases:
    def observer(self):
        observer = object.__new__(processes.ProcessObserver)
        observer.main_pid = 1
        observer.main = Path("/main")
        observer.worker = Path("/worker")
        observer.main_identity = self.identity(1)
        observer.hashes = {observer.worker: "fixed-worker-hash"}
        observer.owned = {}
        observer.unchanged = lambda: None
        return observer

    def identity(self, pid):
        return {"pid": pid, "executable": str(Path("/main" if pid == 1 else "/worker")),
                "start_identity": f"actual-start-{pid}"}

    def measurement(self, pid, identity, **_options):
        return {"status": "ok", "pid": pid, "identity": identity,
                "observed_at": "2026-11-03T00:00:00+00:00", "rss_bytes": 4096}

    def verified(self, observer, pid):
        identity = self.identity(pid)
        observer.owned[pid] = identity
        if not hasattr(observer, "_verified_workers"):
            observer._verified_workers = {}
        observer._verified_workers[pid] = {"identity": identity,
            "executable_sha256": observer.hashes[observer.worker], "observed_at": "prior-real-sample"}

    def ps(self, *pids):
        return SimpleNamespace(stdout="1 0 0.0\n"+"".join(f"{pid} 1 0.0\n" for pid in pids))

    def test_known_worker_esrch_requires_prior_success_and_fresh_absence(self):
        observer = self.observer()
        self.verified(observer, 2)
        def identity(pid):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "gone")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps()]), \
                patch.object(processes, "process_identity", side_effect=identity):
            result = observer.snapshot()
        self.assertEqual(result["children"], [])
        retired = result["terminated_children"][0]
        self.assertEqual(retired["pid"], 2)
        self.assertTrue(retired["pid_absent"])
        self.assertIn("2 1", retired["before_ps"])
        self.assertNotIn("2 1", retired["after_ps"])
        self.assertEqual(retired["previous_verified"], observer._verified_workers[2])

    def test_refresh_observes_new_descendant_and_retained_owned(self):
        observer = self.observer()
        self.verified(observer, 2)
        self.verified(observer, 4)
        def identity(pid):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "gone")
            return self.identity(pid)
        fresh = SimpleNamespace(stdout="1 0 0\n3 1 0\n4 99 0\n")
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), fresh]), \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=self.measurement):
            result = observer.snapshot()
        self.assertEqual([child["pid"] for child in result["children"]], [3, 4])

    def test_typed_memory_esrch_uses_proof_for_actual_identified_worker(self):
        for known, remains, error in ((True, False, ProcessLookupError(errno.ESRCH, "gone")),
                                     (True, True, ProcessLookupError(errno.ESRCH, "live")),
                                     (True, False, ProcessLookupError(errno.EIO, "not ESRCH")),
                                     (False, False, None)):
            with self.subTest(known=known, remains=remains, error=error):
                observer = self.observer()
                if known:
                    self.verified(observer, 2)
                def measurement(pid, identity, **options):
                    self.assertTrue(options.get("raise_on_missing_process", False))
                    if known:
                        raise error
                    return self.measurement(pid, identity) | {"status": "error", "rss_bytes": None,
                                                             "error": "ProcessLookupError: untrusted text"}
                tables = [self.ps(2)]*4 if remains else [self.ps(2), self.ps()]
                with patch.object(processes.subprocess, "run", side_effect=tables), \
                        patch.object(processes, "process_identity", side_effect=self.identity), \
                        patch.object(processes, "sample", side_effect=measurement):
                    if known and (remains or error.errno != errno.ESRCH):
                        with self.assertRaisesRegex(HostEvidenceError, "three attempts" if remains else "without proven exit"):
                            observer.snapshot()
                    else:
                        result = observer.snapshot()
                        if known:
                            self.assertEqual(result["children"], [])
                            self.assertEqual(result["terminated_children"][0]["observation_stage"], "memory")
                        else:
                            self.assertEqual(result["children"][0]["status"], "memory_unobserved")
                            self.assertNotIn("terminated_children", result)

    def test_other_invalid_child_cannot_be_erased_by_memory_esrch_refresh(self):
        for retiring, invalid in ((2, 3), (3, 2)):
            for failure in ("unknown_esrch", "permission", "foreign", "memory", "memory_identity"):
                with self.subTest(retiring=retiring, invalid=invalid, failure=failure):
                    observer = self.observer()
                    self.verified(observer, retiring)
                    if failure == "unknown_esrch":
                        observer.owned[invalid] = self.identity(invalid)
                    def identity(pid):
                        if pid == invalid and failure in ("unknown_esrch", "permission"):
                            raise (ProcessLookupError(errno.ESRCH, "gone") if failure == "unknown_esrch"
                                   else PermissionError(errno.EACCES, "denied"))
                        value = self.identity(pid)
                        return value | {"executable": "/foreign"} if pid == invalid and failure == "foreign" else value
                    def measurement(pid, value, **_options):
                        if pid == retiring:
                            raise ProcessLookupError(errno.ESRCH, "gone during memory")
                        result = self.measurement(pid, value)
                        if failure == "memory":
                            return result | {"status": "error", "rss_bytes": None, "error": "PermissionError"}
                        if failure == "memory_identity":
                            return result | {"identity": value | {"start_identity": "wrong"}}
                        return result
                    with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps()]), \
                            patch.object(processes, "process_identity", side_effect=identity), \
                            patch.object(processes, "sample", side_effect=measurement):
                        with self.assertRaisesRegex(HostEvidenceError, "cannot be discarded"):
                            observer.snapshot()

    def test_non_esrch_memory_errors_never_refresh(self):
        for failure in ("PermissionError", "OSError", "RuntimeError"):
            with self.subTest(failure=failure):
                observer = self.observer()
                self.verified(observer, 2)
                measurement = self.measurement(2, self.identity(2)) | {"status": "error", "rss_bytes": None,
                                                                       "error": failure}
                with patch.object(processes.subprocess, "run", return_value=self.ps(2)) as table_read, \
                        patch.object(processes, "process_identity", side_effect=self.identity), \
                        patch.object(processes, "sample", return_value=measurement):
                    result = observer.snapshot()
                self.assertEqual(result["children"][0]["status"], "memory_unobserved")
                self.assertNotIn("terminated_children", result)
                self.assertEqual(table_read.call_count, 1)
