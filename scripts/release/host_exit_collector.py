from __future__ import annotations

from host_exit_fixtures import APP, COLLECTOR, Path, WORK, closing, contextmanager, json, os, platform, sampler, select, signal, subprocess, sys, tempfile, time, unittest


@unittest.skipUnless(platform.system() == "Darwin", "actual macOS collector/kqueue")
class ActualCollectorExitTests(unittest.TestCase):
    @contextmanager
    def fixture(self, *, child=False, seconds=3):
        WORK.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="collector-actual-", dir=WORK) as directory:
            run = Path(directory)
            (run / "resource-receipts").mkdir()
            worker = run / "worker-fixture"
            worker.write_bytes(b"fixture worker identity\n")
            architecture = "arm64" if platform.machine() == "arm64" else "x86_64"
            app = subprocess.Popen(["/usr/bin/arch", "-"+architecture, sys.executable, "-B", "-c", APP,
                                    str(run), "child" if child else "none"],
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            observer = None
            owned_pid = 0
            owned_identity = None
            try:
                owned_pid = int(app.stdout.readline())
                if owned_pid:
                    owned_identity = sampler.process_identity(owned_pid)
                executable = Path(sampler.process_identity(app.pid)["executable"])
                (run / "app.pid").write_text(str(app.pid)+"\n", encoding="utf-8")
                (run / "launch.json").write_text(json.dumps({"argv":["/usr/bin/arch", "-"+architecture,
                                                                            str(executable)],
                                                            "target":"macos-"+architecture}), encoding="utf-8")
                observer = subprocess.Popen([sys.executable, "-B", str(COLLECTOR), "--run-directory", str(run),
                                             "--executable", str(executable), "--sidecar-executable", str(worker),
                                             "--timeout-seconds", str(seconds)],
                                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                self.wait_for_sample(run, observer, child=child)
                yield run, app, observer, worker
            finally:
                if observer is not None:
                    if observer.poll() is None:
                        observer.terminate()
                    observer.communicate(timeout=5)
                if app.poll() is None:
                    app.terminate()
                app.communicate(timeout=5)
                if owned_pid:
                    try:
                        if sampler.process_identity(owned_pid) == owned_identity:
                            os.kill(owned_pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass

    def wait_for_sample(self, run, observer, *, child):
        deadline = time.monotonic()+5
        with closing(select.kqueue()) as queue:
            descriptor = os.open(run, os.O_RDONLY)
            try:
                queue.control([select.kevent(descriptor, filter=select.KQ_FILTER_VNODE,
                               flags=select.KQ_EV_ADD | select.KQ_EV_CLEAR, fflags=select.KQ_NOTE_WRITE)], 0, 0)
                while time.monotonic() < deadline:
                    journal = run / "memory-receipt-observations.jsonl"
                    if journal.exists():
                        lines = journal.read_bytes().split(b"\n")[:-1]
                        if lines:
                            row = json.loads(lines[-1])
                            if not child or row["kernel_processes"]["children"]:
                                self.assertEqual(row["memory"]["status"], "ok")
                                self.assertGreater(row["memory"]["rss_bytes"], 0)
                                self.assertGreater(row["memory"]["physical_footprint_bytes"], 0)
                                return
                    if observer.poll() is not None:
                        out, error = observer.communicate()
                        self.fail(out+error)
                    queue.control(None, 1, min(0.02, max(0, deadline-time.monotonic())))
                self.fail("real initial OS sample was not written")
            finally:
                os.close(descriptor)

    def exit_app(self, app, code=0):
        app.stdin.write(str(code)+"\n")
        app.stdin.flush()
        actual = app.wait(timeout=5)
        self.assertEqual(actual, code)
        return actual

    def await_missing(self, observer):
        ready, _, _ = select.select([observer.stderr], [], [], 5)
        self.assertTrue(ready, "collector never reported the real missing main")
        line = observer.stderr.readline()
        self.assertIn("main process disappeared; waiting for actual app.exit", line)

    def assert_terminal_missing(self, run):
        for name in ("kernel-processes.after-exit.json", "app-exit-observed.json"):
            self.assertFalse((run / name).exists(), name)

    def test_delayed_real_normal_exit_marker_completes_without_zero_sample(self):
        with self.fixture() as (run, app, observer, _worker):
            actual = self.exit_app(app)
            self.await_missing(observer)
            self.assertIsNone(observer.poll())
            self.assert_terminal_missing(run)
            (run / "app.exit").write_text(str(actual)+"\n", encoding="utf-8")
            out, error = observer.communicate(timeout=5)
            self.assertEqual(observer.returncode, 0, out+error)
            terminal = json.loads((run / "kernel-processes.after-exit.json").read_text(encoding="utf-8"))
            self.assertFalse(terminal["main_alive"])
            self.assertEqual(terminal["children"], [])
            self.assertEqual(json.loads((run / "app-exit-observed.json").read_text(encoding="utf-8"))["exit_code"], actual)
            for row in map(json.loads, (run / "memory-receipt-observations.jsonl").read_text(encoding="utf-8").splitlines()):
                self.assertEqual(row["memory"]["status"], "ok")
                self.assertGreater(row["memory"]["rss_bytes"], 0)
                self.assertGreater(row["memory"]["physical_footprint_bytes"], 0)

    def test_missing_marker_still_expires_at_existing_collection_deadline(self):
        with self.fixture(seconds=2) as (run, app, observer, _worker):
            self.exit_app(app)
            self.await_missing(observer)
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("observation deadline expired", out+error)
            self.assert_terminal_missing(run)

    def test_nonzero_actual_exit_marker_is_rejected(self):
        with self.fixture() as (run, app, observer, _worker):
            actual = self.exit_app(app, 7)
            self.await_missing(observer)
            (run / "app.exit").write_text(str(actual)+"\n", encoding="utf-8")
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("abnormal app exit", out+error)
            self.assert_terminal_missing(run)

    def test_known_os_child_remaining_after_main_exit_is_rejected(self):
        with self.fixture(child=True) as (run, app, observer, _worker):
            actual = self.exit_app(app)
            self.await_missing(observer)
            (run / "app.exit").write_text(str(actual)+"\n", encoding="utf-8")
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("owned child remains", out+error)
            self.assert_terminal_missing(run)

    def test_changed_worker_file_is_rejected_at_finish(self):
        with self.fixture() as (run, app, observer, worker):
            actual = self.exit_app(app)
            self.await_missing(observer)
            worker.write_bytes(b"changed actual worker bytes\n")
            (run / "app.exit").write_text(str(actual)+"\n", encoding="utf-8")
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("actual main/worker inode/stat changed", out+error)
            self.assert_terminal_missing(run)

    def test_zero_marker_cannot_hide_live_main(self):
        with self.fixture() as (run, _app, observer, _worker):
            (run / "app.exit").write_text("0\n", encoding="utf-8")
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("normal main exit was not observed", out+error)
            self.assert_terminal_missing(run)

    @unittest.skipIf(hasattr(os, "geteuid") and os.geteuid() == 0, "root bypasses file read permissions")
    def test_actual_permission_error_is_not_treated_as_normal_exit(self):
        with self.fixture() as (run, _app, observer, _worker):
            (run / "resource-receipts/latest.json").chmod(0)
            out, error = observer.communicate(timeout=5)
            self.assertNotEqual(observer.returncode, 0)
            self.assertIn("[Errno 13]", out+error)
            self.assertNotIn("waiting for actual app.exit", error)
            self.assert_terminal_missing(run)
