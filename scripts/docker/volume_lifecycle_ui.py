from __future__ import annotations

from volume_lifecycle_fixtures import IMAGE, OWNER, OWNER_LABEL, SCRIPT, STREAMING_EVIDENCE_SIZE_MB, docker, hashlib, subprocess, sys, uuid


class UiCases:
    def test_actual_producer_cleanup_success_and_blocked_exit(self):
        for index, status in enumerate((0, 2)):
            fixture = self.make_producer_run(self.run_ids[3 + index])
            cleanup = self.cleanup_producer(fixture, status)
            self.assertEqual(cleanup.returncode, status, cleanup.stdout + cleanup.stderr)
            self.assertEqual((fixture["run_dir"] / "driver-exit.txt").read_text().strip(), str(status))
            self.assertTrue((fixture["run_dir"] / "evidence-export-receipt.json").is_file())
            self.assertTrue((fixture["run_dir"] / "evidence/diagnostic.txt").is_file())
            self.assertEqual(docker("volume", "inspect", fixture["x11"], check=False).returncode, 1)
            self.assertEqual(docker("volume", "inspect", fixture["evidence"], check=False).returncode, 1)

    def test_actual_producer_export_streams_moderate_file_with_exact_hash(self):
        fixture = self.make_producer_run(
            self.run_ids[7], evidence_size_mb=STREAMING_EVIDENCE_SIZE_MB
        )
        cleanup = self.cleanup_producer(fixture, 0)
        self.assertEqual(cleanup.returncode, 0, cleanup.stdout + cleanup.stderr)
        exported_file = fixture["run_dir"] / "evidence" / "large.bin"
        self.assertEqual(exported_file.stat().st_size, STREAMING_EVIDENCE_SIZE_MB * 1024 * 1024)
        actual_hash = hashlib.sha256()
        with exported_file.open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                actual_hash.update(chunk)
        expected = hashlib.sha256()
        for _ in range(STREAMING_EVIDENCE_SIZE_MB):
            expected.update(b"\0" * (1024 * 1024))
        self.assertEqual(actual_hash.digest(), expected.digest())

    def test_actual_docker_archive_producer_failure_preserves_resources(self):
        fixture = self.make_producer_run(self.run_ids[0], remove_observer_tar=True)
        cleanup = self.cleanup_producer(fixture, 0)
        self.assertEqual(cleanup.returncode, 1, cleanup.stdout + cleanup.stderr)
        self.assertIn("functional evidence export failed", cleanup.stderr)
        self.assertEqual((fixture["run_dir"] / "driver-exit.txt").read_text().strip(), "1")
        self.assertFalse((fixture["run_dir"] / "evidence-export-receipt.json").exists())
        self.assertEqual(docker("volume", "inspect", fixture["x11"], check=False).returncode, 0)
        self.assertEqual(docker("volume", "inspect", fixture["evidence"], check=False).returncode, 0)

    def test_actual_producer_forced_stop_preserves_resources_and_diagnostics(self):
        fixture = self.make_producer_run(self.run_ids[5], app_running=True)
        cleanup = self.cleanup_producer(fixture, 0)
        self.assertEqual(cleanup.returncode, 1, cleanup.stdout + cleanup.stderr)
        self.assertTrue((fixture["run_dir"] / "forced-cleanup.txt").is_file())
        self.assertEqual((fixture["run_dir"] / "driver-exit.txt").read_text().strip(), "1")
        self.assertTrue((fixture["run_dir"] / "evidence-export-receipt.json").is_file())
        self.assertEqual(docker("volume", "inspect", fixture["x11"], check=False).returncode, 0)
        self.assertEqual(docker("volume", "inspect", fixture["evidence"], check=False).returncode, 0)
        self.assertEqual(docker("inspect", "-f", "{{.State.Running}}", fixture["app"]).stdout.strip(), "false")

    def test_actual_producer_export_failure_preserves_unexported_evidence(self):
        fixture = self.make_producer_run(self.run_ids[6], block_export=True)
        cleanup = self.cleanup_producer(fixture, 0)
        self.assertEqual(cleanup.returncode, 1, cleanup.stdout + cleanup.stderr)
        self.assertEqual((fixture["run_dir"] / "driver-exit.txt").read_text().strip(), "1")
        self.assertFalse((fixture["run_dir"] / "evidence-export-receipt.json").exists())
        self.assertEqual(docker("volume", "inspect", fixture["x11"], check=False).returncode, 0)
        self.assertEqual(docker("volume", "inspect", fixture["evidence"], check=False).returncode, 0)
        self.assertEqual(docker("inspect", "-f", "{{.State.Running}}", fixture["observer"]).stdout.strip(), "false")

    def test_stopped_running_export_failure_and_rerun_safety(self):
        failed_id, exported_id, rerun_id = self.run_ids[:3]
        self.make_run(failed_id, exported=False)
        self.make_run(exported_id, exported=True, old=True)
        self.make_run(rerun_id, exported=True, old=False)

        failed = self.inspect(failed_id)
        self.assertEqual((failed["status"], failed["reason"]), ("retained", "evidence_not_exported"))
        fresh = self.inspect(rerun_id)
        self.assertEqual((fresh["status"], fresh["reason"]), ("retained", "within_evidence_retention"))

        x11, evidence = f"katana-{exported_id}-x11", f"katana-{exported_id}-evidence"
        container = f"katana-issue376-{uuid.uuid4().hex[:8]}-reference"
        docker("create", "--name", container, "--label", f"{OWNER_LABEL}={OWNER}",
               "--mount", f"type=volume,source={x11},target=/x11",
               "--mount", f"type=volume,source={evidence},target=/evidence",
               IMAGE, "sh", "-c", "sleep 60")
        self.containers.append(container)
        stopped = self.inspect(exported_id)
        self.assertEqual((stopped["status"], stopped["reason"]), ("retained", "container_reference"))
        docker("start", container)
        running = self.inspect(exported_id)
        self.assertEqual((running["status"], running["reason"]), ("retained", "container_reference"))
        docker("stop", "-t", "2", container)
        stopped_again = self.inspect(exported_id)
        self.assertEqual((stopped_again["status"], stopped_again["reason"]), ("retained", "container_reference"))
        docker("rm", container)
        self.containers.remove(container)

        eligible = self.inspect(exported_id)
        self.assertEqual((eligible["status"], eligible["reason"]), ("eligible", "exported_and_retention_elapsed"))
        delete = subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "delete-ui-run", exported_id],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(delete.returncode, 0, delete.stdout + delete.stderr)
        self.volumes.remove(x11)
        self.volumes.remove(evidence)
        self.assertEqual(docker("volume", "inspect", x11, check=False).returncode, 1)
        self.assertEqual(docker("volume", "inspect", evidence, check=False).returncode, 1)
        self.assertIsNotNone(self.inspect(failed_id), "failed unexported evidence was removed")
        self.assertIsNotNone(self.inspect(rerun_id), "new rerun resources were removed")
