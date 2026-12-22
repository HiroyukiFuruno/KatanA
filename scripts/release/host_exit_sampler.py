from __future__ import annotations

from host_exit_fixtures import HostEvidenceError, Path, errno, os, patch, platform, processes, sampler, subprocess, sys, unittest


@unittest.skipUnless(platform.system() in ("Darwin", "Linux"), "external PID sampler platform")
class SamplerAndIdentityBoundaryTests(unittest.TestCase):
    @unittest.skipUnless(platform.system() == "Darwin", "Darwin ESRCH process identity")
    def test_wrapped_actual_missing_pid_is_only_raised_when_opted_in(self):
        child = subprocess.Popen([sys.executable, "-B", "-c", "pass"])
        self.assertEqual(child.wait(timeout=5), 0)
        result = sampler.sample(child.pid)
        self.assertEqual(result["status"], "error")
        self.assertIsNone(result["rss_bytes"])
        with self.assertRaises(ProcessLookupError) as context:
            sampler.sample(child.pid, raise_on_missing_process=True)
        self.assertEqual(context.exception.errno, errno.ESRCH)

    def test_unknown_oserror_does_not_enter_exit_transition(self):
        with patch.object(sampler, "process_identity", side_effect=PermissionError(errno.EACCES, "denied")):
            result = sampler.sample(os.getpid(), raise_on_missing_process=True)
        self.assertEqual(result["status"], "error")
        self.assertIsNone(result["rss_bytes"])
        self.assertIn("PermissionError", result["error"])

    def test_identity_mismatch_does_not_enter_exit_transition(self):
        actual = sampler.process_identity(os.getpid())
        result = sampler.sample(os.getpid(), actual | {"start_identity":"not-current"},
                                raise_on_missing_process=True)
        self.assertEqual(result["status"], "error")
        self.assertIn("identity mismatch", result["error"])

    def test_finish_rejects_pid_reuse_instead_of_calling_it_main_absence(self):
        # WHY: OSのPID再利用を強制せず、実current PIDの照合境界だけ単体で差替える。
        actual = sampler.process_identity(os.getpid())
        executable = Path(actual["executable"])
        observer = processes.ProcessObserver(os.getpid(), executable, executable)
        with patch.object(processes, "process_identity", return_value=actual | {"start_identity":"different"}):
            with self.assertRaises(HostEvidenceError):
                observer.finish()

    @unittest.skipUnless(platform.system() == "Darwin", "Darwin ESRCH ps/identity race")
    def test_real_ps_identity_exit_race_remains_typed_and_never_zero(self):
        child = subprocess.Popen([sys.executable, "-B", "-c",
                                  'import sys; print("ready",flush=True); sys.stdin.readline()'],
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        try:
            self.assertEqual(child.stdout.readline().strip(), "ready")
            executable = Path(sampler.process_identity(child.pid)["executable"])
            observer = processes.ProcessObserver(child.pid, executable, executable)
            original = subprocess.run

            def ps_then_exit(arguments, **kwargs):
                result = original(arguments, **kwargs)
                self.assertIn(child.pid, processes.process_table(result.stdout))
                child.stdin.write("exit\n")
                child.stdin.flush()
                self.assertEqual(child.wait(timeout=5), 0)
                return result

            with patch.object(processes.subprocess, "run", side_effect=ps_then_exit):
                with self.assertRaises(ProcessLookupError) as context:
                    observer.snapshot()
            self.assertEqual(context.exception.errno, errno.ESRCH)
            self.assertFalse(observer.finish()["main_alive"])
        finally:
            if child.poll() is None:
                child.terminate()
            child.communicate(timeout=5)
