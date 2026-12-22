from __future__ import annotations

from volume_lifecycle_fixtures import IMAGE, OWNER, OWNER_LABEL, PURPOSE_LABEL, Path, RUN_LABEL, SCRIPT, datetime, docker, json, subprocess, sys, tempfile, timedelta, timezone, uuid


class EnvironmentCases:
    def setUp(self):
        self.before_volumes = set(docker("volume", "ls", "-q").stdout.splitlines())
        self.temp = tempfile.TemporaryDirectory(prefix="issue376-root-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.run_ids = [f"docker-ui-functional.issue376-{uuid.uuid4().hex[:8]}" for _ in range(8)]
        self.volumes = []
        self.containers = []

    def tearDown(self):
        for container in self.containers:
            state = docker("inspect", "-f", "{{.State.Running}}", container, check=False)
            if state.returncode == 0 and state.stdout.strip() == "true":
                docker("stop", "-t", "2", container, check=False)
            docker("rm", container, check=False)
        for volume in self.volumes:
            docker("volume", "rm", volume, check=False)
        after_volumes = set(docker("volume", "ls", "-q").stdout.splitlines())
        self.assertEqual(after_volumes, self.before_volumes, "fixture cleanup changed a pre-existing volume")

    def make_run(self, run_id, *, exported, old=False):
        x11 = f"katana-{run_id}-x11"
        evidence = f"katana-{run_id}-evidence"
        for name, purpose in ((x11, "ui-x11"), (evidence, "ui-evidence")):
            docker("volume", "create", "--label", f"{OWNER_LABEL}={OWNER}", "--label", f"{PURPOSE_LABEL}={purpose}",
                   "--label", f"{RUN_LABEL}={run_id}", name)
            self.volumes.append(name)
        run_dir = self.root / "tmp" / run_id
        evidence_dir = run_dir / "evidence"
        evidence_dir.mkdir(parents=True)
        (evidence_dir / "diagnostic.txt").write_text("few-byte fixture evidence\n", encoding="utf-8")
        if exported:
            record = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(self.root), "record-export", run_id,
                 "--x11-volume", x11, "--evidence-volume", evidence],
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(record.returncode, 0, record.stdout + record.stderr)
            receipt_path = run_dir / "evidence-export-receipt.json"
            receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
            if old:
                receipt["exported_at"] = (datetime.now(timezone.utc) - timedelta(days=31)).isoformat()
                receipt_path.write_text(json.dumps(receipt), encoding="utf-8")
        return x11, evidence

    def inspect(self, run_id):
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "preview"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        preview = json.loads(result.stdout)
        return next((run for run in preview["ui_runs"] if run["run_id"] == run_id), None)


    def create_labeled_volume(self, name, purpose="ci-cache", owner=OWNER, run_id=None):
        labels = ["--label", f"{OWNER_LABEL}={owner}", "--label", f"{PURPOSE_LABEL}={purpose}"]
        if run_id:
            labels.extend(["--label", f"{RUN_LABEL}={run_id}"])
        docker("volume", "create", *labels, name)
        self.volumes.append(name)
        return name

    def manager(self, *args, input_text=None):
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), *args],
            input=input_text, capture_output=True, text=True, check=False,
        )

    def make_producer_run(self, run_id, *, app_running=False, block_export=False,
                          evidence_size_mb=0, remove_observer_tar=False):
        x11, evidence = f"katana-{run_id}-x11", f"katana-{run_id}-evidence"
        for name, purpose in ((x11, "ui-x11"), (evidence, "ui-evidence")):
            self.create_labeled_volume(name, purpose, run_id=run_id)
        run_dir = self.root / "tmp" / run_id
        run_dir.mkdir(parents=True)
        app_name, observer_name = f"katana-{run_id}-app", f"katana-{run_id}-observer"
        mounts = ["--mount", f"type=volume,src={x11},dst=/tmp/.X11-unix",
                  "--mount", f"type=volume,src={evidence},dst=/evidence"]
        observer_id = docker(
            "run", "-d", "--name", observer_name,
            "--label", f"{OWNER_LABEL}={OWNER}", "--label", f"{RUN_LABEL}={run_id}",
            *mounts, IMAGE, "sh", "-c", "echo fixture-evidence > /evidence/diagnostic.txt; sleep 60",
        ).stdout.strip()
        self.containers.append(observer_name)
        if evidence_size_mb:
            docker("exec", observer_id, "dd", "if=/dev/zero", "of=/evidence/large.bin",
                   "bs=1M", f"count={evidence_size_mb}")
        if remove_observer_tar:
            docker("exec", observer_id, "mv", "/bin/tar", "/bin/tar.fixture-disabled")
        app_command = "echo fixture-app > /evidence/app.txt; sleep 60" if app_running else "echo fixture-app > /evidence/app.txt"
        app_id = docker(
            "run", "-d", "--name", app_name,
            "--label", f"{OWNER_LABEL}={OWNER}", "--label", f"{RUN_LABEL}={run_id}",
            *mounts, IMAGE, "sh", "-c", app_command,
        ).stdout.strip()
        self.containers.append(app_name)
        if not app_running:
            self.assertEqual(docker("wait", app_id).stdout.strip(), "0")
        (run_dir / "app.id").write_text(app_id + "\n", encoding="utf-8")
        (run_dir / "observer.id").write_text(observer_id + "\n", encoding="utf-8")
        if block_export:
            (run_dir / "evidence").write_text("block export destination\n", encoding="utf-8")
        return {
            "run_id": run_id, "run_dir": run_dir, "x11": x11, "evidence": evidence,
            "app": app_name, "observer": observer_name,
        }
