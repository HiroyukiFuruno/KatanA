from __future__ import annotations

from watch_fixtures import IsolatedWatchTmp, MarkerCapture, ROOT, WATCH, contextlib, io, json, patch, sys, unittest


class WatchStatusTests(IsolatedWatchTmp, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.directory = self.private_tmp / "case"
        self.directory.mkdir()

    def status(self):
        return WATCH.Status(self.directory / "status.json", self.directory / "watch.jsonl",
                            "open", self.directory / "run", "qa-cycle01-office")

    @staticmethod
    def parse_marker(output, prefix):
        lines = [line for line in output.splitlines() if line.startswith(prefix)]
        if len(lines) != 1:
            raise AssertionError(f"expected one {prefix!r} marker, got {len(lines)}")
        return json.loads(lines[0][len(prefix):])

    def test_ready_marker_follows_status_and_log_fsync(self):
        count = 0

        def fsync(_fd):
            nonlocal count
            count += 1

        output = MarkerCapture(lambda: count)
        with patch.object(WATCH.os, "fsync", side_effect=fsync), contextlib.redirect_stdout(output):
            status = self.status()
            try:
                status.write("watching_open", True, pid=123, ready_seq=9)
            finally:
                status.close()

        row = self.parse_marker(output.getvalue(), "HOST_WATCH_READY ")
        self.assertGreaterEqual(output.fsyncs_at_markers[0], 4)
        self.assertEqual(row, json.loads((self.directory / "status.json").read_text(encoding="utf-8")))
        self.assertTrue(row["watcher_ready"])
        self.assertNotIn("HOST_WATCH_DONE ", output.getvalue())

    def test_done_marker_follows_finished_status_and_log_fsync(self):
        count = 0

        def fsync(_fd):
            nonlocal count
            count += 1

        output = MarkerCapture(lambda: count)
        with patch.object(WATCH.os, "fsync", side_effect=fsync), contextlib.redirect_stdout(output):
            status = self.status()
            try:
                status.write("finished", False, result_path="result.json", close_seq=11)
            finally:
                status.close()

        row = self.parse_marker(output.getvalue(), "HOST_WATCH_DONE ")
        self.assertGreaterEqual(output.fsyncs_at_markers[0], 4)
        self.assertEqual(row, json.loads((self.directory / "status.json").read_text(encoding="utf-8")))
        self.assertEqual(row["state"], "finished")

    def test_not_ready_states_emit_no_marker(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = self.status()
            try:
                status.write("watching_open", False, pid=123)
                status.write("waiting_post_closed_sample", False, pid=123)
            finally:
                status.close()
        self.assertEqual(output.getvalue(), "")

    def test_repeated_ready_state_emits_only_once(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = self.status()
            try:
                status.write("watching_open", True, pid=123)
                status.write("watching_open", True, pid=123)
            finally:
                status.close()
        self.assertEqual(output.getvalue().count("HOST_WATCH_READY "), 1)

    def test_status_fsync_failure_emits_no_ready_marker(self):
        count = 0

        def fsync(_fd):
            nonlocal count
            count += 1
            if count == 3:
                raise OSError("status fsync failed")

        output = io.StringIO()
        with patch.object(WATCH.os, "fsync", side_effect=fsync), contextlib.redirect_stdout(output):
            status = self.status()
            try:
                with self.assertRaisesRegex(OSError, "status fsync failed"):
                    status.write("watching_open", True, pid=123)
            finally:
                status.close()
        self.assertNotIn("HOST_WATCH_READY ", output.getvalue())

    def test_log_fsync_failure_emits_no_ready_marker(self):
        count = 0

        def fsync(_fd):
            nonlocal count
            count += 1
            if count == 4:
                raise OSError("log fsync failed")

        output = io.StringIO()
        with patch.object(WATCH.os, "fsync", side_effect=fsync), contextlib.redirect_stdout(output):
            status = self.status()
            try:
                with self.assertRaisesRegex(OSError, "log fsync failed"):
                    status.write("watching_open", True, pid=123)
            finally:
                status.close()
        self.assertNotIn("HOST_WATCH_READY ", output.getvalue())

    def test_status_replace_failure_emits_no_ready_marker(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = self.status()
            try:
                with patch.object(WATCH.os, "replace", side_effect=OSError("replace failed")):
                    with self.assertRaisesRegex(OSError, "replace failed"):
                        status.write("watching_open", True, pid=123)
            finally:
                status.close()
        self.assertNotIn("HOST_WATCH_READY ", output.getvalue())

    def test_foreign_status_owner_is_rejected_before_ready_marker(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = self.status()
            try:
                path = self.directory / "status.json"
                row = json.loads(path.read_text(encoding="utf-8"))
                row["watch_id"] = "foreign-owner"
                path.write_text(json.dumps(row), encoding="utf-8")
                with self.assertRaisesRegex(WATCH.WatchError, "ownership changed"):
                    status.write("watching_open", True, pid=123)
            finally:
                status.close()
        self.assertNotIn("HOST_WATCH_READY ", output.getvalue())

    def test_existing_status_file_is_never_overwritten(self):
        path = self.directory / "status.json"
        path.write_text("keep", encoding="utf-8")
        with self.assertRaisesRegex(WATCH.WatchError, "output already exists"):
            WATCH.Status(path, self.directory / "watch.jsonl", "open", self.directory / "run", "qa")
        self.assertEqual(path.read_text(encoding="utf-8"), "keep")

    def test_status_file_outside_private_tmp_is_rejected(self):
        with self.assertRaisesRegex(WATCH.WatchError, "must be under tmp/pr405-resolution"):
            WATCH.safe_new(ROOT / "scripts" / "release" / "unused-status.json", "status file")

    def test_symlink_status_file_is_rejected(self):
        target = self.directory / "target.json"
        target.write_text("keep", encoding="utf-8")
        link = self.directory / "status-link.json"
        try:
            link.symlink_to(target)
        except OSError as error:
            if sys.platform == "win32" and getattr(error, "winerror", None) == 1314:
                self.skipTest("Windows symlink privilege is unavailable in this runner")
            raise
        with self.assertRaisesRegex(WATCH.WatchError, "output already exists"):
            WATCH.safe_new(link, "status file")
        self.assertEqual(target.read_text(encoding="utf-8"), "keep")
