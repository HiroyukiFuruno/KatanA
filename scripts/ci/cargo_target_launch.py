from __future__ import annotations

from cargo_target_fixtures import copy_lease, INITIALIZER, Path, ROOT, SIGNATURE, os, shutil, subprocess, sys, tempfile, unittest, zipfile


class LaunchCases:
    def test_external_cache_requires_opt_in_and_safe_absolute_owned_path(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            root = base / "repo"
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            target = base / "external cache"
            prefix = [sys.executable, str(initializer)]
            default = subprocess.run(prefix + [str(target)], cwd=root, capture_output=True, text=True)
            self.assertNotEqual(0, default.returncode)
            self.assertFalse(target.exists())
            command = prefix + ["--allow-external-target", str(target), "--run", sys.executable,
                                "-c", "import sys; print(sys.argv[1])", "argument with spaces"]
            for _ in range(2):
                result = subprocess.run(command, cwd=root, capture_output=True, text=True)
                self.assertEqual(0, result.returncode, result.stdout + result.stderr)
                self.assertEqual("argument with spaces", result.stdout.strip())
            self.assertTrue((target / "CACHEDIR.TAG").read_bytes().startswith(SIGNATURE))
            for rejected in (base / "unowned", root / "src/cache", root / ".git/cache",
                             Path("../relative-cache")):
                if rejected == base / "unowned":
                    rejected.mkdir()
                    (rejected / "keep").write_text("unchanged")
                result = subprocess.run(prefix + ["--allow-external-target", str(rejected)],
                                        cwd=root, capture_output=True, text=True)
                self.assertNotEqual(0, result.returncode, str(rejected))
            self.assertEqual("unchanged", (base / "unowned/keep").read_text())
            invalid = base / "invalid"
            invalid.mkdir()
            (invalid / "CACHEDIR.TAG").write_text("invalid")
            result = subprocess.run(prefix + ["--allow-external-target", str(invalid)],
                                    cwd=root, capture_output=True, text=True)
            self.assertNotEqual(0, result.returncode)
            self.assertEqual("invalid", (invalid / "CACHEDIR.TAG").read_text())
            other_repository = base / "other-repository"
            (other_repository / ".git").mkdir(parents=True)
            result = subprocess.run(prefix + ["--allow-external-target", str(other_repository / "target")],
                                    cwd=root, capture_output=True, text=True)
            self.assertNotEqual(0, result.returncode)
            self.assertFalse((other_repository / "target").exists())
            if os.name == "posix":
                link = base / "linked"
                link.symlink_to(target, target_is_directory=True)
                result = subprocess.run(prefix + ["--allow-external-target", str(link / "nested")],
                                        cwd=root, capture_output=True, text=True)
                self.assertNotEqual(0, result.returncode)
                self.assertFalse((target / "nested").exists())

    def test_screenshot_fixture_is_generated_after_owned_target_initialization(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            generator = ROOT / "scripts/screenshot/generate_external_hyperlink_pptx.py"
            source = ROOT / "scripts/screenshot/fixtures/v0-22-38-multi-format/representative.pptx"
            target = root / "target"
            fixture = target / "screenshot-fixtures/linked.pptx"
            result = subprocess.run(
                [sys.executable, str(initializer), str(target), "--run", sys.executable,
                 str(generator), "--source", str(source), "--output", str(fixture)],
                cwd=root, capture_output=True, text=True, timeout=60)
            self.assertEqual(0, result.returncode, result.stdout + result.stderr)
            self.assertTrue((target / "CACHEDIR.TAG").read_bytes().startswith(SIGNATURE))
            with zipfile.ZipFile(fixture) as archive:
                relationships = archive.read("ppt/slides/_rels/slide1.xml.rels")
            self.assertIn(b"rIdKatanaExternalHyperlink", relationships)

    @unittest.skipUnless(os.name == "nt", "Windows CreateProcess executable search regression")
    def test_windows_producer_uses_environment_path_before_system32(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            initializer = root / "scripts/ci/cargo_target_init.py"
            initializer.parent.mkdir(parents=True)
            shutil.copyfile(INITIALIZER, initializer)
            copy_lease(initializer)
            self.assertTrue((Path(os.environ["SystemRoot"]) / "System32/cmd.exe").is_file())
            binary = root / "bin/cmd.exe"
            binary.parent.mkdir()
            built = subprocess.run(
                ["rustc", "--edition", "2024", "-", "-o", str(binary)],
                input='fn main() { println!("{}", std::env::args().skip(1).collect::<Vec<_>>().join("|")); }',
                capture_output=True, text=True, timeout=60)
            self.assertEqual(0, built.returncode, built.stdout + built.stderr)
            environment = os.environ.copy()
            environment["PATH"] = str(binary.parent) + os.pathsep + environment.get("PATH", "")
            environment.pop("CARGO_TARGET_DIR", None)
            environment.pop("CARGO_BUILD_TARGET_DIR", None)
            for executable in ("cmd.exe", ".\\bin\\cmd.exe", str(binary)):
                with self.subTest(executable=executable):
                    result = subprocess.run(
                        [sys.executable, str(initializer), str(root / "target"), "--run", executable,
                         "explicit-path-producer", "argument with spaces"],
                        cwd=root, env=environment, capture_output=True, text=True, timeout=15)
                    self.assertEqual(0, result.returncode, result.stdout + result.stderr)
                    self.assertEqual("explicit-path-producer|argument with spaces", result.stdout.strip())
            environment["PATH"] = str(root / "missing")
            missing = subprocess.run(
                [sys.executable, str(initializer), str(root / "target"), "--run", "cmd.exe"],
                cwd=root.parent, env=environment, capture_output=True, text=True, timeout=15)
            self.assertNotEqual(0, missing.returncode)
            self.assertIn("producer executable not found on PATH", missing.stderr)
