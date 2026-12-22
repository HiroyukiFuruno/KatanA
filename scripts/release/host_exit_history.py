from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, errno, patch, processes


class HistoryCases:
    def test_previously_unverified_or_live_worker_esrch_is_not_retired(self):
        for known, remains, error in [(False, False, ProcessLookupError(errno.ESRCH, "gone")),
                                     (True, True, ProcessLookupError(errno.ESRCH, "still live")),
                                     (True, False, PermissionError(errno.EACCES, "denied")),
                                     (True, False, OSError(errno.EIO, "I/O failure"))]:
            with self.subTest(known=known, remains=remains, error=type(error).__name__):
                observer = self.observer()
                observer.owned[2] = self.identity(2)
                if known:
                    self.verified(observer, 2)
                def identity(pid):
                    if pid == 2:
                        raise error
                    return self.identity(pid)
                tables = [self.ps(2)]*4 if remains else [self.ps(2), self.ps()]
                with patch.object(processes.subprocess, "run", side_effect=tables), \
                        patch.object(processes, "process_identity", side_effect=identity):
                    if remains:
                        with self.assertRaisesRegex(HostEvidenceError, "three attempts"):
                            observer.snapshot()
                        continue
                    result = observer.snapshot()
                self.assertEqual(result["children"][0]["status"], "identity_unobserved")
                self.assertNotIn("terminated_children", result)

    def test_pid_reuse_and_main_identity_change_are_rejected(self):
        for changed_pid in (1, 2):
            with self.subTest(pid=changed_pid):
                observer = self.observer()
                self.verified(observer, 2)
                def identity(pid):
                    result = self.identity(pid)
                    return result | {"start_identity": "reused"} if pid == changed_pid else result
                with patch.object(processes.subprocess, "run", return_value=self.ps(2)), \
                        patch.object(processes, "process_identity", side_effect=identity):
                    with self.assertRaises(HostEvidenceError):
                        observer.snapshot()

    def test_failed_memory_cannot_establish_verified_worker_history(self):
        observer = self.observer()
        with patch.object(processes.subprocess, "run", return_value=self.ps(2)), \
                patch.object(processes, "process_identity", side_effect=self.identity), \
                patch.object(processes, "sample", return_value={"status": "error", "rss_bytes": None}):
            first = observer.snapshot()
        self.assertEqual(first["children"][0]["status"], "memory_unobserved")
        self.assertIn(2, observer.owned)
        self.assertNotIn(2, getattr(observer, "_verified_workers", {}))
        def identity(pid):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "gone")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", return_value=self.ps(2)) as table_read, \
                patch.object(processes, "process_identity", side_effect=identity):
            second = observer.snapshot()
        self.assertEqual(second["children"][0]["status"], "identity_unobserved")
        self.assertNotIn("terminated_children", second)
        self.assertEqual(table_read.call_count, 1)

    def test_completed_worker_history_survives_refresh_before_next_attempt(self):
        observer = self.observer()
        identities = {2: self.identity(2), 3: self.identity(3)}
        identity_calls = {2: 0, 3: 0}

        def identity(pid):
            if pid == 1:
                return self.identity(pid)
            identity_calls[pid] += 1
            if pid == 3:
                raise ProcessLookupError(errno.ESRCH, "worker B exited")
            if pid == 2 and identity_calls[pid] == 2:
                raise ProcessLookupError(errno.ESRCH, "worker A exited")
            return identities[pid]

        tables = [self.ps(2, 3), self.ps(2), self.ps()]
        with patch.object(processes.subprocess, "run", side_effect=tables), \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=self.measurement):
            result = observer.snapshot()

        self.assertEqual(result["children"], [])
        self.assertEqual([row["pid"] for row in result["terminated_children"]], [2])
        self.assertEqual(result["terminated_children"][0]["previous_verified"]["identity"], identities[2])
        self.assertNotIn("identity_unobserved", [child["status"] for child in result["children"]])

    def test_failed_refresh_followup_does_not_persist_verified_history(self):
        observer = self.observer()
        identities = {2: self.identity(2), 3: self.identity(3), 4: self.identity(4)}
        observer.owned[4] = identities[4]
        identity_calls = {2: 0, 3: 0, 4: 0}

        def identity(pid):
            if pid == 1:
                return self.identity(pid)
            identity_calls[pid] += 1
            if pid == 3:
                raise ProcessLookupError(errno.ESRCH, "worker B exited")
            if pid == 4 and identity_calls[pid] == 2:
                return identities[pid] | {"start_identity": "reused"}
            return identities[pid]

        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3, 4), self.ps(2, 4)]), \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=self.measurement):
            with self.assertRaisesRegex(HostEvidenceError, "owned child PID/start/path changed"):
                observer.snapshot()

        self.assertNotIn(2, getattr(observer, "_verified_workers", {}))
