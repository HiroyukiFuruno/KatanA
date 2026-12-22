from __future__ import annotations

from cargo_target_fixtures import copy_lease, INITIALIZER, Path, nullcontext, os, queue, run_clean_guard, shutil, subprocess, sys, target_lease, tempfile, threading


class ProcessesCases:
    def test_producer_lifetime_blocks_clean(self):
        self.assert_producer_lifetime(shared_parent=False)

    def test_producer_runs_under_existing_shared_parent_lease(self):
        self.assert_producer_lifetime(shared_parent=True)

    def test_nested_screenshot_targets_block_both_cleans_until_real_process_exits(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            manifest = root / "Cargo.toml"
            manifest.write_text('[package]\nname="nested-lease"\nversion="0.0.0"\nedition="2024"\n')
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn probe() {}\n")
            (root / "Cargo.lock").write_text('version = 3\n\n[[package]]\nname = "nested-lease"\nversion = "0.0.0"\n')
            parent = root / "target"
            child = parent / "screenshot-harness"
            driver = root / "producer.py"
            source = ('use std::io; fn main() { println!("running"); '
                      'let mut line = String::new(); io::stdin().read_line(&mut line).unwrap(); }')
            driver.write_text(
                "import subprocess,sys\nfrom pathlib import Path\n"
                f"binary=Path({str(child / 'probe.exe')!r})\n"
                f"source={source!r}\n"
                "subprocess.run(['rustc','--edition','2024','-','-o',str(binary)],"
                "input=source,text=True,check=True)\n"
                "raise SystemExit(subprocess.run([str(binary)]).returncode)\n")
            command = [sys.executable, str(initializer), str(parent), "--run",
                       sys.executable, str(initializer), str(child), "--run", sys.executable, str(driver)]
            process = subprocess.Popen(command, cwd=root, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                       stderr=subprocess.STDOUT, text=True)
            try:
                self.assertEqual("running", self.read_stage(process))
                for target in (parent, child):
                    environment = os.environ.copy() | {"CARGO_TARGET_DIR": str(target)}
                    environment.pop("CARGO_BUILD_TARGET_DIR", None)
                    cleaned = run_clean_guard(manifest, environment)
                    self.assertEqual(75, cleaned.returncode, cleaned.stdout + cleaned.stderr)
                    self.assertTrue((target / "CACHEDIR.TAG").is_file())
                process.stdin.write("continue\n")
                process.stdin.flush()
                output, _ = process.communicate(timeout=60)
                self.assertEqual(0, process.returncode, output)
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.communicate(timeout=15)

    def assert_producer_lifetime(self, shared_parent):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            manifest = root / "Cargo.toml"
            manifest.write_text('[package]\nname="producer-lease-probe"\nversion="0.0.0"\nedition="2024"\n')
            (root / "Cargo.lock").write_text(
                'version = 3\n\n[[package]]\nname = "producer-lease-probe"\nversion = "0.0.0"\n')
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn probe() {}\n")
            target = root / "target"
            binary = target / "contract-tests/producer.exe"
            driver = root / "producer.py"
            source = ('use std::io; fn main() { println!("running"); '
                      'let mut line = String::new(); io::stdin().read_line(&mut line).unwrap(); }')
            driver.write_text(
                "import subprocess,sys\nfrom pathlib import Path\n"
                f"binary=Path({str(binary)!r})\n"
                "binary.parent.mkdir(parents=True,exist_ok=True)\n"
                "compiler=subprocess.Popen(['rustc','--edition','2024','-','-o',str(binary)],"
                "stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)\n"
                "print('compiling',flush=True)\nsys.stdin.readline()\n"
                f"output,_=compiler.communicate({source!r},timeout=60)\n"
                "if compiler.returncode: raise SystemExit(output)\n"
                "raise SystemExit(subprocess.run([str(binary)]).returncode)\n")
            environment = os.environ.copy()
            environment.pop("CARGO_BUILD_TARGET_DIR", None)
            environment["CARGO_TARGET_DIR"] = str(target)
            # WHY: push検査の親leaseを残したまま、子producerの初期化と実行を検査する。
            parent_lease = target_lease(target, exclusive=False) if shared_parent else nullcontext()
            with parent_lease:
                process = subprocess.Popen(
                    [sys.executable, str(initializer), "--run", sys.executable, str(driver)],
                    cwd=root, env=environment, stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
                try:
                    for stage in ("compiling", "running"):
                        self.assertEqual(stage, self.read_stage(process))
                        cleaned = run_clean_guard(manifest, environment)
                        self.assertEqual(75, cleaned.returncode, cleaned.stdout + cleaned.stderr)
                        if os.name == "posix":
                            self.assertIn("target lease", cleaned.stderr)
                        elif os.name == "nt" and not shared_parent:
                            self.assertIn("unsupported lock filesystem platform", cleaned.stderr)
                        self.assertTrue((target / "CACHEDIR.TAG").is_file())
                        if stage == "running":
                            self.assertTrue(binary.is_file())
                        process.stdin.write("continue\n")
                        process.stdin.flush()
                    output, _ = process.communicate(timeout=60)
                    self.assertEqual(0, process.returncode, output)
                finally:
                    if process.poll() is None:
                        process.terminate()
                        process.communicate(timeout=15)
            cleaned = run_clean_guard(manifest, environment)
            self.assertEqual(0 if os.name == "posix" else 75,
                             cleaned.returncode, cleaned.stdout + cleaned.stderr)
            if os.name == "nt":
                self.assertIn("unsupported lock filesystem platform", cleaned.stderr)
            self.assertEqual(os.name != "posix", target.exists())

    def read_stage(self, process):
        received = queue.Queue()
        threading.Thread(target=lambda: received.put(process.stdout.readline()), daemon=True).start()
        try:
            return received.get(timeout=15).strip()
        except queue.Empty:
            self.fail("producer did not reach the next process barrier")
