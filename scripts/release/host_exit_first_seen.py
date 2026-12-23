from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, SimpleNamespace, errno, patch, processes


class FirstSeenCases:
    def test_invalid_other_child_cannot_disappear_across_refresh_in_either_pid_order(self):
        for retiring, invalid in ((2, 3), (3, 2)):
            for failure in ("unknown_esrch", "permission", "foreign", "memory", "memory_identity"):
                with self.subTest(retiring=retiring, invalid=invalid, failure=failure):
                    observer = self.observer()
                    self.verified(observer, retiring)
                    if failure == "unknown_esrch":
                        observer.owned[invalid] = self.identity(invalid)
                    inspected = []
                    def identity(pid):
                        inspected.append(pid)
                        if pid == retiring or (pid == invalid and failure == "unknown_esrch"):
                            raise ProcessLookupError(errno.ESRCH, "gone")
                        if pid == invalid and failure == "permission":
                            raise PermissionError(errno.EACCES, "denied")
                        value = self.identity(pid)
                        return value | {"executable": "/foreign"} if pid == invalid and failure == "foreign" else value
                    def measurement(pid, value, **_options):
                        result = self.measurement(pid, value)
                        if pid == invalid and failure == "memory":
                            return result | {"status": "error", "rss_bytes": None}
                        if pid == invalid and failure == "memory_identity":
                            return result | {"identity": value | {"start_identity": "wrong"}}
                        return result
                    with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps()]), \
                            patch.object(processes, "process_identity", side_effect=identity), \
                            patch.object(processes, "sample", side_effect=measurement):
                        with self.assertRaisesRegex(HostEvidenceError, "cannot be discarded"):
                            observer.snapshot()
                    self.assertIn(invalid, inspected)

    def test_first_seen_esrch_records_only_unknown_retirement_and_rescans_all_children(self):
        observer = self.observer()
        def identity(pid):
            if pid in (2, 3):
                raise ProcessLookupError(errno.ESRCH, "first seen then exited")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps(4), self.ps(4)]), \
                patch.object(processes, "process_identity", side_effect=identity), \
                patch.object(processes, "sample", side_effect=self.measurement):
            result = observer.snapshot()
        self.assertEqual([child["pid"] for child in result["children"]], [4])
        self.assertEqual([row["pid"] for row in result["unknown_retired_children"]], [2, 3])
        self.assertNotIn("terminated_children", result)
        for row in result["unknown_retired_children"]:
            self.assertEqual(row["classification"], "UNKNOWN-RETIRED")
            self.assertTrue(row["pid_absent"])
            self.assertFalse(set(row) & {"identity", "role", "executable_sha256", "memory", "previous_verified"})
            self.assertNotIn(row["pid"], observer.owned)
            self.assertNotIn(row["pid"], observer._verified_workers)

    def test_first_seen_live_reparented_permission_or_non_esrch_is_not_retired(self):
        for kind in ("live", "reparented", "permission", "non_esrch", "unknown_oserror"):
            with self.subTest(kind=kind):
                observer = self.observer()
                def identity(pid):
                    if pid == 1:
                        return self.identity(pid)
                    if kind == "permission":
                        raise PermissionError(errno.EACCES, "denied")
                    if kind == "unknown_oserror":
                        raise OSError(errno.EIO, "unknown error")
                    raise ProcessLookupError(errno.EIO if kind == "non_esrch" else errno.ESRCH, "gone")
                fresh = SimpleNamespace(stdout="1 0 0\n2 99 0\n") if kind == "reparented" else self.ps(2)
                tables = [self.ps(2), fresh, fresh, fresh] if kind in ("live", "reparented") else [self.ps(2)]
                with patch.object(processes.subprocess, "run", side_effect=tables) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity):
                    if kind in ("live", "reparented"):
                        with self.assertRaisesRegex(HostEvidenceError, "three attempts"):
                            observer.snapshot()
                        self.assertEqual(table_read.call_count, 4)
                        continue
                    result = observer.snapshot()
                self.assertEqual(result["children"][0]["status"], "identity_unobserved")
                self.assertNotIn("unknown_retired_children", result)
                self.assertEqual(table_read.call_count, 2 if kind in ("live", "reparented") else 1)
