from __future__ import annotations

from cargo_target_fixtures import copy_lease, INITIALIZER, Path, ROOT, SIGNATURE, json, os, re, run_clean_guard, shutil, subprocess, sys, tempfile


class LockingCases:
    def test_real_contract_producers_then_build_clean_and_reclean(self):
        recipes = (ROOT / "just/tests.just").read_text(encoding="utf-8")
        for name in ("test-commonmark-html-trace", "test-wgpu-native-surface-size"):
            with self.subTest(recipe=name), tempfile.TemporaryDirectory() as directory:
                root = Path(directory).resolve()
                (root / "src").mkdir()
                (root / "src/lib.rs").write_text("pub fn probe() {}\n")
                manifest = root / "Cargo.toml"
                manifest.write_text('[package]\nname="cache-init-probe"\nversion="0.0.0"\nedition="2024"\n')
                for source in (
                    "vendor/egui_commonmark_upstream/egui_commonmark/src/parsers/pulldown/html_trace_summary.rs",
                    "vendor/egui-wgpu/src/native_surface_size.rs",
                ):
                    destination = root / source
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(ROOT / source, destination)
                if INITIALIZER.exists():
                    destination = root / "scripts/ci/cargo_target_init.py"
                    destination.parent.mkdir(parents=True)
                    shutil.copyfile(INITIALIZER, destination)
                    copy_lease(destination)
                recipe = re.search(rf"(?m)^{name}:.*\n(?:[ \t]+.*\n)+", recipes).group()
                environment = os.environ.copy()
                shell = "bash"
                if os.name == "nt":
                    shell = environment.get("KATANA_GUARD_BASH_EXECUTABLE", "")
                    self.assertTrue(shell, "KATANA_GUARD_BASH_EXECUTABLE must identify the running Git Bash")
                    shell_path = Path(shell)
                    self.assertTrue(shell_path.is_absolute(),
                                    f"Git Bash must be a native absolute path: {shell}")
                    # WHY: recipe内の --run bash も、WSLではなく外側と同じGit Bashを使う。
                    environment["PATH"] = str(shell_path.parent) + os.pathsep + environment.get("PATH", "")
                (root / "justfile").write_text(
                    f'set shell := [{json.dumps(shell, ensure_ascii=False)}, "-uc"]\nRTK_CMD := ""\n' + recipe,
                    encoding="utf-8")
                environment.pop("CARGO_TARGET_DIR", None)
                environment.pop("CARGO_BUILD_TARGET_DIR", None)
                result = subprocess.run(["just", name], cwd=root, env=environment,
                                        capture_output=True, text=True, timeout=60)
                self.assertEqual(0, result.returncode, result.stdout + result.stderr)
                target = root / "target"
                contract_target = root / "tmp/contract-test-cache"
                tag = contract_target / "CACHEDIR.TAG"
                self.assertFalse(target.exists(), "standalone rustc must not create the Cargo target")
                self.assertTrue(tag.is_file(), "contract producer must tag its own cache")
                self.assertTrue(tag.read_bytes().startswith(SIGNATURE))
                environment["CARGO_TARGET_DIR"] = str(target)
                built = subprocess.run(["cargo", "build", "--offline", "--manifest-path", str(manifest)],
                                       env=environment, capture_output=True, text=True, timeout=60)
                self.assertEqual(0, built.returncode, built.stderr)
                for _ in range(2):
                    cleaned = run_clean_guard(manifest, environment)
                    self.assertEqual(0 if os.name == "posix" else 75,
                                     cleaned.returncode, cleaned.stdout + cleaned.stderr)
                if os.name == "posix":
                    self.assertFalse(target.exists())
                self.assertTrue(tag.is_file(), "Cargo cleanup must not consume the standalone cache")

    def test_initializer_preserves_unowned_invalid_and_linked_paths(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            for name in ("unowned", "invalid", "linked"):
                target = root / name
                if name == "linked":
                    if os.name != "posix":
                        continue
                    target.symlink_to(root / "unowned", target_is_directory=True)
                else:
                    target.mkdir()
                    (target / "keep.txt").write_text("keep")
                    if name == "invalid":
                        (target / "CACHEDIR.TAG").write_text("invalid")
                result = subprocess.run([sys.executable, str(initializer), str(target)],
                                        capture_output=True, text=True, timeout=10)
                self.assertNotEqual(0, result.returncode)
                self.assertIn("refused safely", result.stderr)
                self.assertEqual("keep", (target / "keep.txt").read_text())
                if name == "invalid":
                    self.assertEqual("invalid", (target / "CACHEDIR.TAG").read_text())
                else:
                    self.assertFalse((target / "CACHEDIR.TAG").exists())

    def test_empty_target_and_existing_valid_tag_are_preserved(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            target = root / "target"
            target.mkdir()
            command = [sys.executable, str(initializer)]
            result = subprocess.run(command, capture_output=True, text=True, timeout=10)
            self.assertEqual(0, result.returncode, result.stderr)
            tag = target / "CACHEDIR.TAG"
            original = tag.read_bytes()
            (target / "keep.txt").write_text("keep")
            result = subprocess.run(command, capture_output=True, text=True, timeout=10)
            self.assertEqual(0, result.returncode, result.stderr)
            self.assertEqual(original, tag.read_bytes())
            self.assertEqual("keep", (target / "keep.txt").read_text())

    def test_parallel_initializers_share_the_creation_lock(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            code = ("import runpy,sys; from pathlib import Path; "
                    "sys.stdin.read(1); path=sys.argv[1]; sys.path.insert(0,str(Path(path).parent)); "
                    "sys.argv=[path]; runpy.run_path(path,run_name='__main__')")
            children = [subprocess.Popen([sys.executable, "-c", code, str(initializer)],
                                         stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                         stderr=subprocess.PIPE, text=True) for _ in range(6)]
            try:
                for child in children:
                    child.stdin.write("x")
                    child.stdin.flush()
                for child in children:
                    output, errors = child.communicate(timeout=15)
                    self.assertEqual(0, child.returncode, output + errors)
            finally:
                for child in children:
                    if child.poll() is None:
                        child.terminate()
                    child.communicate(timeout=15)
            self.assertTrue((root / "target/CACHEDIR.TAG").read_bytes().startswith(SIGNATURE))
