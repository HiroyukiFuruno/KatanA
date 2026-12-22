from __future__ import annotations

from host_exit_fixtures import Path, errno, patch, processes, sampler, subprocess, sys, time


class NativeWorkerCases:
    def actual_worker_exit(self, stage):
        # WHY: unitの境界hookで終了順序だけ決め、PID/identity/RSS/再取得psは実OSを使う。
        script = '''
import subprocess, sys
def spawn():
    child = subprocess.Popen([sys.executable,"-B","-c","import sys; sys.stdin.readline()"],stdin=subprocess.PIPE)
    print(child.pid,flush=True)
    return child
child=spawn()
for command in sys.stdin:
    if command.strip()=="replace":
        child.stdin.write(b"exit\\n"); child.stdin.flush()
        print(child.wait(timeout=5),flush=True)
        child=spawn()
    elif command.strip()=="zombie":
        child.stdin.write(b"exit\\n"); child.stdin.flush()
        print("exit-requested",flush=True)
    elif command.strip()=="reap":
        print(child.wait(timeout=5),flush=True)
        child=spawn()
    elif command.strip()=="reap-final":
        print(child.wait(timeout=5),flush=True)
        child=None
    elif command.strip()=="exit-final":
        child.stdin.write(b"exit\\n"); child.stdin.flush()
        print(child.wait(timeout=5),flush=True)
        child=None
    else:
        if child is not None:
            child.stdin.write(b"exit\\n"); child.stdin.flush()
            child.wait(timeout=5)
        break
'''
        app = subprocess.Popen([sys.executable, "-B", "-c", script], stdin=subprocess.PIPE,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")
        try:
            worker_pid = int(app.stdout.readline())
            executable = Path(sampler.process_identity(app.pid)["executable"])
            observer = processes.ProcessObserver(app.pid, executable, executable)
            if stage in ("first_seen", "zombie_unknown", "zombie_identified", "zombie_identified_after", "memory_first"):
                self.assertNotIn(worker_pid, observer.owned)
                self.assertNotIn(worker_pid, getattr(observer, "_verified_workers", {}))
            else:
                initial = observer.snapshot()
                self.assertEqual([row["pid"] for row in initial["children"]], [worker_pid])
                self.assertEqual(initial["children"][0]["memory"]["status"], "ok")
            original_identity = processes.process_identity
            original_read = sampler._read_memory
            original_run = subprocess.run
            replaced = []
            exit_requested = []
            zombie_proofs = []
            snapshot_reads = []
            distinct_children, distinct_completed = [worker_pid], []
            def replace_worker():
                if exit_requested:
                    return
                exit_requested.append(True)
                app.stdin.write("zombie\n" if stage.startswith("zombie_") else "replace\n"); app.stdin.flush()
                if stage.startswith("zombie_"):
                    self.assertEqual(app.stdout.readline().strip(), "exit-requested")
                    deadline = time.monotonic()+5
                    while time.monotonic() < deadline:
                        state = original_run(["ps", "-p", str(worker_pid), "-o", "stat="],
                                             check=True, capture_output=True, text=True, timeout=5).stdout.strip()
                        if state.startswith("Z"):
                            with self.assertRaises(ProcessLookupError) as missing:
                                original_identity(worker_pid)
                            self.assertEqual(missing.exception.errno, errno.ESRCH)
                            break
                    else:
                        self.fail("actual worker did not become an unreaped zombie")
                else:
                    self.assertEqual(app.stdout.readline().strip(), "0")
                    replaced.append(int(app.stdout.readline()))
            def identity(pid):
                if stage == "distinct_final":
                    if pid == distinct_children[-1] and pid not in distinct_completed:
                        app.stdin.write("replace\n" if len(distinct_children) < 3 else "exit-final\n")
                        app.stdin.flush()
                        self.assertEqual(app.stdout.readline().strip(), "0")
                        distinct_completed.append(pid)
                        if len(distinct_children) < 3:
                            distinct_children.append(int(app.stdout.readline()))
                    return original_identity(pid)
                if pid == worker_pid:
                    replace_worker()
                return original_identity(pid)
            def read_memory(result, pid, system):
                if pid == worker_pid and stage in ("memory_before", "memory_first", "zombie_identified"):
                    replace_worker()
                original_read(result, pid, system)
                if pid == worker_pid and stage in ("memory_after", "zombie_identified_after"):
                    replace_worker()
            def ps_then_reap(arguments, **options):
                observed = original_run(arguments, **options)
                if arguments == ["ps", "-axo", "pid=,ppid=,%cpu="]:
                    snapshot_reads.append(observed.stdout)
                if (arguments == ["ps", "-axo", "pid=,ppid=,%cpu="] and stage.startswith("zombie_")
                        and exit_requested and not replaced):
                    self.assertIn(worker_pid, processes.process_table(observed.stdout))
                    with self.assertRaises(ProcessLookupError) as missing:
                        original_identity(worker_pid)
                    self.assertEqual(missing.exception.errno, errno.ESRCH)
                    zombie_proofs.append(worker_pid)
                    if stage == "zombie_final" and len(snapshot_reads) < 3:
                        return observed
                    app.stdin.write("reap-final\n" if stage == "zombie_final" else "reap\n"); app.stdin.flush()
                    self.assertEqual(app.stdout.readline().strip(), "0")
                    replaced.append(worker_pid if stage == "zombie_final" else int(app.stdout.readline()))
                return observed
            boundary = (patch.object(processes, "process_identity", side_effect=identity) if stage in ("identity", "first_seen", "zombie_known", "zombie_unknown", "zombie_final", "distinct_final")
                        else patch.object(sampler, "_read_memory", side_effect=read_memory))
            with boundary, patch.object(processes.subprocess, "run", side_effect=ps_then_reap):
                result = observer.snapshot()
            if stage == "distinct_final":
                self.assertEqual(len(snapshot_reads), 4)
                self.assertEqual(distinct_completed, distinct_children)
                for pid, table in zip(distinct_children, snapshot_reads[:3]):
                    self.assertIn(pid, processes.process_table(table))
                    self.assertNotIn(pid, processes.process_table(snapshot_reads[3]))
                self.assertEqual(result["children"], [])
                self.assertEqual(result["terminated_children"][0]["pid"], worker_pid)
                self.assertEqual([row["pid"] for row in result["unknown_retired_children"]], distinct_children[1:])
                self.assertTrue(all(row["pid_absent"] for row in result["unknown_retired_children"]))
                app.stdin.write("quit\n"); app.stdin.flush()
                self.assertEqual(app.wait(timeout=5), 0)
                self.assertEqual(observer.finish()["children"], [])
                return
            if stage == "zombie_final":
                self.assertEqual(len(snapshot_reads), 4)
                self.assertEqual(zombie_proofs, [worker_pid, worker_pid])
                self.assertIn(worker_pid, processes.process_table(snapshot_reads[2]))
                self.assertNotIn(worker_pid, processes.process_table(snapshot_reads[3]))
                self.assertEqual(result["children"], [])
                self.assertEqual(len(result["pending_child_probes"]), 2)
                self.assertEqual(result["terminated_children"][0]["pid"], worker_pid)
                self.assertTrue(result["terminated_children"][0]["pid_absent"])
                app.stdin.write("quit\n"); app.stdin.flush()
                self.assertEqual(app.wait(timeout=5), 0)
                self.assertEqual(observer.finish()["children"], [])
                return
            if stage == "zombie_identified":
                self.assertEqual(result["children"][0]["pid"], worker_pid)
                self.assertEqual(result["children"][0]["status"], "memory_unobserved")
                self.assertIn("non-positive memory values", result["children"][0]["memory"]["error"])
                self.assertNotIn("pending_child_probes", result)
                self.assertNotIn("identified_retired_children", result)
                app.stdin.write("reap\n"); app.stdin.flush()
                self.assertEqual(app.stdout.readline().strip(), "0")
                int(app.stdout.readline())
                app.stdin.write("quit\n"); app.stdin.flush()
                self.assertEqual(app.wait(timeout=5), 0)
                self.assertEqual(observer.finish()["children"], [])
                return
            self.assertEqual([row["pid"] for row in result["children"]], replaced)
            self.assertGreater(result["children"][0]["memory"]["rss_bytes"], 0)
            self.assertGreater(result["children"][0]["memory"]["physical_footprint_bytes"], 0)
            unknown = stage in ("first_seen", "zombie_unknown")
            identified = stage in ("memory_first", "zombie_identified_after")
            diagnostics = result["unknown_retired_children" if unknown else "identified_retired_children" if identified else "terminated_children"]
            self.assertTrue(diagnostics[0]["pid_absent"])
            self.assertEqual(diagnostics[0]["pid"], worker_pid)
            self.assertEqual(diagnostics[0]["observation_stage"],
                             "identity" if stage in ("identity", "first_seen") or stage.startswith("zombie_") else "memory")
            if unknown:
                self.assertEqual(diagnostics[0]["classification"], "UNKNOWN-RETIRED")
                self.assertFalse(set(diagnostics[0]) & {"identity", "role", "executable_sha256", "memory", "previous_verified"})
            if identified:
                self.assertEqual(diagnostics[0]["classification"], "IDENTIFIED-RETIRED")
                self.assertEqual(diagnostics[0]["identified_identity"]["executable"], str(executable))
                self.assertNotIn("previous_verified", diagnostics[0])
                self.assertNotIn("memory", diagnostics[0])
            if stage.startswith("zombie_"):
                self.assertEqual(zombie_proofs, [worker_pid])
                self.assertEqual(len(result["pending_child_probes"]), 1)
                self.assertFalse(result["pending_child_probes"][0]["pid_absent"])
                self.assertIn(worker_pid, processes.process_table(result["pending_child_probes"][0]["after_ps"]))
            app.stdin.write("quit\n"); app.stdin.flush()
            self.assertEqual(app.wait(timeout=5), 0)
            self.assertEqual(observer.finish()["children"], [])
        finally:
            if app.poll() is None:
                app.terminate()
            app.communicate(timeout=5)
