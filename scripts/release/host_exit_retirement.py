from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, Path, errno, patch, processes


class RetirementCases:
    def test_known_unclassified_child_cannot_be_downgraded_to_unknown_retired(self):
        observer = self.observer()
        foreign = self.identity(2) | {"executable": str(Path("/foreign"))}
        with patch.object(processes.subprocess, "run", return_value=self.ps(2)), \
                patch.object(processes, "process_identity", side_effect=lambda pid: foreign if pid == 2 else self.identity(pid)), \
                patch.object(processes, "sample", side_effect=self.measurement):
            initial = observer.snapshot()
        self.assertEqual(initial["children"][0]["role"], "unclassified_descendant")
        def identity(pid):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "known foreign exited")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", return_value=self.ps(2)) as table_read, \
                patch.object(processes, "process_identity", side_effect=identity):
            result = observer.snapshot()
        self.assertEqual(result["children"][0]["status"], "identity_unobserved")
        self.assertNotIn("unknown_retired_children", result)
        self.assertEqual(table_read.call_count, 1)

    def test_any_retired_pid_reappearance_in_later_whole_table_is_rejected(self):
        for known in (False, True):
            for same_attempt in (False, True):
                with self.subTest(known=known, same_attempt=same_attempt):
                    observer = self.observer()
                    if known:
                        self.verified(observer, 2)
                    def identity(pid):
                        if pid != 1:
                            raise ProcessLookupError(errno.ESRCH, "exited")
                        return self.identity(pid)
                    tables = [self.ps(2, 3) if same_attempt else self.ps(2), self.ps(3), self.ps(2)]
                    with patch.object(processes.subprocess, "run", side_effect=tables), \
                            patch.object(processes, "process_identity", side_effect=identity):
                        with self.assertRaisesRegex(HostEvidenceError, "retired child PID reappeared"):
                            observer.snapshot()

    def test_first_seen_retirement_cannot_erase_other_invalid_child_in_either_order(self):
        for retiring, invalid in ((2, 3), (3, 2)):
            for failure in ("permission", "foreign", "memory", "owned_unclassified", "pid_reuse"):
                with self.subTest(retiring=retiring, invalid=invalid, failure=failure):
                    observer = self.observer()
                    if failure in ("owned_unclassified", "pid_reuse"):
                        observer.owned[invalid] = self.identity(invalid) | {"executable": str(Path("/foreign"))}
                    def identity(pid):
                        if pid == retiring or (pid == invalid and failure == "owned_unclassified"):
                            raise ProcessLookupError(errno.ESRCH, "exited")
                        if pid == invalid and failure == "permission":
                            raise PermissionError(errno.EACCES, "denied")
                        value = self.identity(pid)
                        return value | {"executable": str(Path("/foreign"))} if pid == invalid and failure == "foreign" else value
                    def measurement(pid, value, **_options):
                        result = self.measurement(pid, value)
                        return result | {"status": "error", "rss_bytes": None} if failure == "memory" else result
                    with patch.object(processes.subprocess, "run", side_effect=[self.ps(2, 3), self.ps()]), \
                            patch.object(processes, "process_identity", side_effect=identity), \
                            patch.object(processes, "sample", side_effect=measurement):
                        with self.assertRaises(HostEvidenceError):
                            observer.snapshot()

    def test_refresh_is_bounded_and_later_invalid_child_still_fails(self):
        for final_invalid in (False, True):
            with self.subTest(final_invalid=final_invalid):
                observer = self.observer()
                for pid in (2, 3, 4):
                    self.verified(observer, pid)
                def identity(pid):
                    if pid == 5:
                        raise PermissionError(errno.EACCES, "later invalid child")
                    if pid != 1:
                        raise ProcessLookupError(errno.ESRCH, "gone")
                    return self.identity(pid)
                tables = [self.ps(2), self.ps(3), self.ps(4, 5) if final_invalid else self.ps(4), self.ps()]
                with patch.object(processes.subprocess, "run", side_effect=tables) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity):
                    if final_invalid:
                        with self.assertRaisesRegex(HostEvidenceError, "cannot be discarded"):
                            observer.snapshot()
                    else:
                        result = observer.snapshot()
                        self.assertEqual(result["children"], [])
                        self.assertEqual([row["pid"] for row in result["terminated_children"]], [2, 3, 4])
                        self.assertTrue(all(row["pid_absent"] for row in result["terminated_children"]))
                self.assertEqual(table_read.call_count, 4)
