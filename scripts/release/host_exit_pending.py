from __future__ import annotations

from host_exit_fixtures import SimpleNamespace, errno, patch, processes


class PendingCases:
    def pending_boundary(self, category):
        observer = self.observer()
        if category == "verified":
            self.verified(observer, 2)
        def identity(pid):
            if pid == 2 and category != "identified":
                raise ProcessLookupError(errno.ESRCH, "same pending child")
            return self.identity(pid)
        def measurement(pid, value, **options):
            if pid == 2:
                raise ProcessLookupError(errno.ESRCH, "same identified pending child")
            return self.measurement(pid, value, **options)
        return observer, identity, measurement

    def assert_final_retirement(self, result, observer, category):
        key = {"verified": "terminated_children", "identified": "identified_retired_children",
               "unknown": "unknown_retired_children"}[category]
        self.assertEqual(result["children"], [])
        self.assertTrue(result["main_alive"])
        self.assertEqual(len(result["pending_child_probes"]), 2)
        self.assertTrue(all(not row["pid_absent"] for row in result["pending_child_probes"]))
        self.assertEqual(len(result[key]), 1)
        row = result[key][0]
        self.assertEqual(row["pid"], 2)
        self.assertTrue(row["pid_absent"])
        self.assertNotIn(2, processes.process_table(row["after_ps"]))
        self.assertFalse(set(row) & {"memory", "role", "rss_bytes"})
        if category == "verified":
            self.assertEqual(row["previous_verified"], observer._verified_workers[2])
        else:
            self.assertEqual(row["classification"], category.upper()+"-RETIRED")
            self.assertNotIn("previous_verified", row)
            self.assertNotIn(2, getattr(observer, "_verified_workers", {}))
            if category == "unknown":
                self.assertNotIn("identified_identity", row)
            else:
                self.assertEqual(row["identified_identity"], self.identity(2))

    def test_same_pending_pid_final_refresh_absence_completes_without_fourth_attempt(self):
        for category in ("verified", "identified", "unknown"):
            with self.subTest(category=category):
                observer, identity, measurement = self.pending_boundary(category)
                tables = [self.ps(2), self.ps(2), self.ps(2), SimpleNamespace(stdout="1 0 7.5\n")]
                with patch.object(processes.subprocess, "run", side_effect=tables) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", side_effect=measurement):
                    result = observer.snapshot()
                self.assertEqual(table_read.call_count, 4)
                self.assertEqual(result["main_cpu_percent"], 7.5)
                self.assert_final_retirement(result, observer, category)

    def test_earlier_pending_resolution_and_distinct_retirement_accept_final_empty(self):
        observer = self.observer()
        for pid in (2, 3):
            self.verified(observer, pid)
        def identity(pid):
            if pid != 1:
                raise ProcessLookupError(errno.ESRCH, "distinct child churn")
            return self.identity(pid)
        with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps(2), self.ps(3), self.ps()]) as table_read, \
                patch.object(processes, "process_identity", side_effect=identity):
            result = observer.snapshot()
        self.assertEqual(table_read.call_count, 4)
        self.assertEqual(result["children"], [])
        self.assertEqual([row["pid"] for row in result["terminated_children"]], [2, 3])
        self.assertTrue(all(row["pid_absent"] for row in result["terminated_children"]))
        self.assertEqual(len(result["pending_child_probes"]), 1)

    def test_distinct_retirements_final_empty_preserves_each_classification(self):
        for category in ("verified", "identified", "unknown"):
            with self.subTest(category=category):
                observer = self.observer()
                if category == "verified":
                    for pid in (2, 3, 4):
                        self.verified(observer, pid)
                def identity(pid):
                    if pid != 1 and category != "identified":
                        raise ProcessLookupError(errno.ESRCH, "distinct retired child")
                    return self.identity(pid)
                def measurement(_pid, _identity, **_options):
                    raise ProcessLookupError(errno.ESRCH, "distinct identified retirement")
                with patch.object(processes.subprocess, "run", side_effect=[self.ps(2), self.ps(3), self.ps(4), self.ps()]) as table_read, \
                        patch.object(processes, "process_identity", side_effect=identity), \
                        patch.object(processes, "sample", side_effect=measurement):
                    result = observer.snapshot()
                self.assertEqual(table_read.call_count, 4)
                self.assertEqual(result["children"], [])
                self.assert_distinct_classifications(result, category)

    def assert_distinct_classifications(self, result, category):
        key = {"verified": "terminated_children", "identified": "identified_retired_children",
               "unknown": "unknown_retired_children"}[category]
        self.assertEqual([row["pid"] for row in result[key]], [2, 3, 4])
        for row in result[key]:
            self.assertTrue(row["pid_absent"])
            self.assertFalse(set(row) & {"memory", "rss_bytes", "role"})
            if category == "unknown":
                self.assertFalse(set(row) & {"identified_identity", "previous_verified", "identity"})
                self.assertEqual(row["classification"], "UNKNOWN-RETIRED")
