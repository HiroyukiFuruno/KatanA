from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, SimpleNamespace, errno, patch, processes


class RefreshCases:
    def test_final_pending_absence_cannot_discard_new_or_retained_owned_candidates(self):
        for candidate in ("new", "foreign", "owned_reparented"):
            with self.subTest(candidate=candidate):
                observer, pending_identity, measurement = self.pending_boundary("verified")
                if candidate == "owned_reparented":
                    self.verified(observer, 3)
                def identity(pid):
                    value = pending_identity(pid)
                    return value | {"executable": "/foreign"} if pid == 3 and candidate == "foreign" else value
                fresh = SimpleNamespace(stdout="1 0 0\n3 99 0\n") if candidate == "owned_reparented" else self.ps(3)
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2)]*3+[fresh]) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", side_effect=measurement):
                    with self.assertRaisesRegex(HostEvidenceError, "three attempts"):
                        observer.snapshot()
                self.assertEqual(table_read.call_count, 4)

    def test_final_pending_retirement_cannot_erase_invalid_other_child(self):
        for pending_pid, invalid in ((2, 3), (3, 2)):
            with self.subTest(pending=pending_pid):
                observer = self.observer()
                self.verified(observer, pending_pid)
                def identity(pid):
                    if pid == pending_pid:
                        raise ProcessLookupError(errno.ESRCH, "same pending child")
                    if pid == invalid:
                        raise PermissionError(errno.EACCES, "invalid final other child")
                    return self.identity(pid)
                tables = [self.ps(pending_pid)]*2+[self.ps(pending_pid, invalid), self.ps()]
                with patch.object(processes.subprocess, "run", side_effect=tables) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity):
                    with self.assertRaisesRegex(HostEvidenceError, "cannot be discarded"):
                        observer.snapshot()
                self.assertEqual(table_read.call_count, 4)

    def test_final_pending_retirement_requires_unchanged_live_main(self):
        for failure in ("absent", "changed_fresh", "changed_tail"):
            with self.subTest(failure=failure):
                observer, pending_identity, measurement = self.pending_boundary("verified")
                main_calls = []
                def identity(pid):
                    value = pending_identity(pid)
                    if pid == 1:
                        main_calls.append(pid)
                        if len(main_calls) == {"changed_fresh": 6, "changed_tail": 7}.get(failure):
                            return value | {"start_identity": "changed-main"}
                    return value
                fresh = SimpleNamespace(stdout="") if failure == "absent" else self.ps()
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2)]*3+[fresh]) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", side_effect=measurement):
                    expected = ProcessLookupError if failure == "absent" else HostEvidenceError
                    message = "absent from the OS table" if failure == "absent" else "main PID/start/path changed"
                    with self.assertRaisesRegex(expected, message):
                        observer.snapshot()
                self.assertEqual(table_read.call_count, 4)

    def test_persistent_pending_failure_keeps_existing_final_table_and_probe_diagnostic(self):
        observer, identity, measurement = self.pending_boundary("identified")
        final = self.ps(2)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2)]*3+[final]) as table_read, \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=measurement):
            with self.assertRaisesRegex(HostEvidenceError, "OS child snapshot did not stabilize within three attempts") as rejected:
                observer.snapshot()
        self.assertEqual(table_read.call_count, 4)
        message = str(rejected.exception)
        self.assertIn(f"final_ps={final.stdout!r}", message)
        self.assertIn("'pid': 2", message)
        self.assertIn("'observation_stage': 'memory'", message)
        self.assertIn("'category': 'identified'", message)
        self.assertIn(f"'identified_identity': {self.identity(2)!r}", message)
        self.assertIn("'pid_absent': False", message)
        self.assertIn("last_refresh_resolved_pending=False", message)
        self.assertIn("retired_pids=[]", message)

    def test_pending_pid_must_resolve_to_actual_positive_worker(self):
        for known in (False, True):
            with self.subTest(known=known):
                observer = self.observer()
                if known:
                    self.verified(observer, 2)
                child_calls = []
                def identity(pid):
                    if pid == 2:
                        child_calls.append(pid)
                        if len(child_calls) == 1:
                            raise ProcessLookupError(errno.ESRCH, "pending but globally present")
                    return self.identity(pid)
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps(2)]), \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", side_effect=self.measurement):
                    result = observer.snapshot()
                self.assertEqual([child["pid"] for child in result["children"]], [2])
                self.assertEqual(len(result["pending_child_probes"]), 1)
                self.assertFalse(result["pending_child_probes"][0]["pid_absent"])
                self.assertNotIn("unknown_retired_children", result)
                self.assertNotIn("terminated_children", result)
