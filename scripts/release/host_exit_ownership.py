from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, Path, SimpleNamespace, errno, patch, processes


class OwnershipCases:
    def test_initial_reparented_verified_worker_remains_tracked_until_proven_absent(self):
        observer = self.observer()
        self.verified(observer, 2)
        def identity(pid):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "reparented exiting worker")
            return self.identity(pid)
        reparented = SimpleNamespace(stdout="1 0 0\n2 99 0\n")
        with patch.object(processes.subprocess, "run", side_effect=[reparented, reparented, self.ps()]), \
                patch.object(processes, "process_identity", side_effect=identity):
            result = observer.snapshot()
        self.assertEqual(result["terminated_children"][0]["pid"], 2)
        self.assertEqual(result["pending_child_probes"][0]["ppid"], 99)
        self.assertEqual(result["children"], [])

    def test_first_sample_esrch_records_actual_identified_retirement_without_prior_rss(self):
        observer = self.observer()
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps()]), \
                patch.object(processes, "process_identity", side_effect=self.identity), \
                patch.object(processes, "sample", side_effect=ProcessLookupError(errno.ESRCH, "first memory read")):
            result = observer.snapshot()
        diagnostic = result["identified_retired_children"][0]
        self.assertEqual(diagnostic["classification"], "IDENTIFIED-RETIRED")
        self.assertEqual(diagnostic["identified_identity"], self.identity(2))
        self.assertFalse(set(diagnostic) & {"memory", "previous_verified", "role"})
        self.assertEqual(result["children"], [])
        self.assertNotIn(2, getattr(observer, "_verified_workers", {}))

    def test_unknown_pending_upgrades_to_identified_after_real_identity_before_memory_esrch(self):
        observer = self.observer()
        calls = []
        def identity(pid):
            if pid == 2:
                calls.append(pid)
                if len(calls) == 1:
                    raise ProcessLookupError(errno.ESRCH, "unknown pending")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps(2), self.ps()]), \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=ProcessLookupError(errno.ESRCH, "identified then exit")):
            result = observer.snapshot()
        self.assertNotIn("unknown_retired_children", result)
        self.assertEqual(result["identified_retired_children"][0]["identified_identity"], self.identity(2))
        original = result["pending_child_probes"][0]
        self.assertEqual(original["category"], "unknown")
        self.assertNotIn("identified_identity", original)
        self.assertEqual(result["children"], [])

    def test_pending_pid_absent_from_descendants_and_owned_still_gets_global_absence_check(self):
        observer = self.observer()
        def identity(pid):
            if pid != 1:
                raise ProcessLookupError(errno.ESRCH, "pending then absent")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps(2, 3), self.ps()]), \
                patch.object(processes, "process_identity", side_effect=identity):
            result = observer.snapshot()
        self.assertEqual({row["pid"] for row in result["unknown_retired_children"]}, {2, 3})
        self.assertTrue(all(row["pid_absent"] for row in result["unknown_retired_children"]))
        self.assertEqual(result["children"], [])

    def test_pending_identity_reuse_foreign_permission_and_memory_errors_stay_rejected(self):
        for failure in ("reuse", "foreign", "permission", "memory", "reparented_unresolved", "unknown_reparented_live"):
            with self.subTest(failure=failure):
                observer = self.observer()
                if failure != "unknown_reparented_live":
                    self.verified(observer, 2)
                calls = []
                def identity(pid):
                    if pid == 2:
                        calls.append(pid)
                        if len(calls) == 1 or failure == "reparented_unresolved":
                            raise ProcessLookupError(errno.ESRCH, "pending")
                        if failure == "permission":
                            raise PermissionError(errno.EACCES, "denied after pending")
                        value = self.identity(pid)
                        if failure == "reuse":
                            return value | {"start_identity": "changed"}
                        if failure == "foreign":
                            return value | {"executable": str(Path("/foreign"))}
                    return self.identity(pid)
                fresh = SimpleNamespace(stdout="1 0 0\n2 99 0\n") if failure in ("reparented_unresolved", "unknown_reparented_live") else self.ps(2)
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), fresh, fresh, fresh]), \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", return_value={"status": "error", "error": "PermissionError"}):
                    with self.assertRaises(HostEvidenceError):
                        observer.snapshot()

    def test_pending_probe_cannot_erase_invalid_other_child_in_either_pid_order(self):
        for pending_pid, invalid in ((2, 3), (3, 2)):
            with self.subTest(pending=pending_pid):
                observer = self.observer()
                self.verified(observer, pending_pid)
                def identity(pid):
                    if pid == pending_pid:
                        raise ProcessLookupError(errno.ESRCH, "globally present")
                    if pid == invalid:
                        raise PermissionError(errno.EACCES, "invalid other child")
                    return self.identity(pid)
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps(pending_pid)]), \
                        patch.object(processes, "process_identity", side_effect=identity):
                    with self.assertRaisesRegex(HostEvidenceError, "cannot be discarded"):
                        observer.snapshot()
