from __future__ import annotations

from volume_lifecycle_fixtures import IMAGE, ROOT, SCRIPT, docker, json, os, select, subprocess, sys, uuid


class CacheCases:
    def cleanup_producer(self, fixture, initial_status):
        return subprocess.run([
            sys.executable, str(ROOT / "scripts/docker/ui-functional-cleanup.py"),
            "--root", str(self.root), "--run-dir", str(fixture["run_dir"]),
            "--run-id", fixture["run_id"], "--app-name", fixture["app"],
            "--observer-name", fixture["observer"],
            "--app-id-file", str(fixture["run_dir"] / "app.id"),
            "--observer-id-file", str(fixture["run_dir"] / "observer.id"),
            "--x11-volume", fixture["x11"], "--evidence-volume", fixture["evidence"],
            "--initial-status", str(initial_status),
        ], capture_output=True, text=True, check=False)

    def test_cache_preview_and_real_targeted_delete_guards(self):
        target = self.create_labeled_volume(f"katana-issue376-{uuid.uuid4().hex[:8]}-cache")
        shared = self.create_labeled_volume(f"katana-issue376-{uuid.uuid4().hex[:8]}-shared", "shared-ci-cache")
        foreign = self.create_labeled_volume(f"katana-issue376-{uuid.uuid4().hex[:8]}-foreign", owner="Other/Repo")
        preview = self.manager("preview")
        self.assertEqual(preview.returncode, 0, preview.stdout + preview.stderr)
        caches = {item["volume"]: item for item in json.loads(preview.stdout)["ci_caches"]}
        self.assertIn(target, caches)
        self.assertEqual(caches[target]["purpose"], "ci-cache")
        self.assertIn(caches[target]["size_status"], {"available", "unknown"})
        self.assertIn(caches[target]["reference_status"], {"known", "unknown"})
        self.assertEqual(caches[shared]["deletion"], "not_supported")
        self.assertNotIn(foreign, caches)

        shared_delete = self.manager("delete-cache", shared, input_text=shared + "\n")
        self.assertEqual(shared_delete.returncode, 2)
        self.assertEqual(docker("volume", "inspect", shared, check=False).returncode, 0)
        foreign_delete = self.manager("delete-cache", foreign, input_text=foreign + "\n")
        self.assertEqual(foreign_delete.returncode, 2)
        self.assertEqual(docker("volume", "inspect", foreign, check=False).returncode, 0)

        container = f"katana-issue376-{uuid.uuid4().hex[:8]}-cache-ref"
        docker("create", "--name", container, "--mount", f"type=volume,src={target},dst=/cache",
               IMAGE, "sh", "-c", "sleep 60")
        self.containers.append(container)
        blocked = self.manager("delete-cache", target, input_text=target + "\n")
        self.assertEqual(blocked.returncode, 2)
        self.assertEqual(docker("volume", "inspect", target, check=False).returncode, 0)
        docker("rm", container)
        self.containers.remove(container)

        confirmation = subprocess.Popen(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "delete-cache", target],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )
        ready, _, _ = select.select([confirmation.stdout], [], [], 10)
        if not ready:
            confirmation.kill()
            confirmation.communicate()
            self.fail("cache deletion prompt did not arrive")
        prompt = os.read(confirmation.stdout.fileno(), 4096).decode()
        self.assertIn(target, prompt)
        race_container = f"katana-issue376-{uuid.uuid4().hex[:8]}-cache-race"
        docker("create", "--name", race_container, "--mount", f"type=volume,src={target},dst=/cache",
               IMAGE, "sh", "-c", "sleep 60")
        self.containers.append(race_container)
        confirmation.stdin.write(target + "\n")
        confirmation.stdin.flush()
        stdout, stderr = confirmation.communicate(timeout=15)
        self.assertEqual(confirmation.returncode, 2, stdout + stderr)
        self.assertIn("container_reference", stdout)
        self.assertEqual(docker("volume", "inspect", target, check=False).returncode, 0)
        docker("rm", race_container)
        self.containers.remove(race_container)

        deleted = self.manager("delete-cache", target, input_text=target + "\n")
        self.assertEqual(deleted.returncode, 0, deleted.stdout + deleted.stderr)
        self.volumes.remove(target)
        self.assertEqual(docker("volume", "inspect", target, check=False).returncode, 1)
