"""Docker依存キャッシュのtrusted opt-in契約を検査する。"""

import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
BASE = {name: ROOT / f"platforms/{name}/ci/compose.yml" for name in ("linux", "windows")}
OVERRIDE = {name: ROOT / f"platforms/{name}/ci/compose.cache.yml" for name in ("linux", "windows")}
WRAPPER = ROOT / "scripts/ci/docker_cache_wrapper.sh"
LOCK = ROOT / "scripts/ci/docker_cache_lock.sh"
RUNNER = ROOT / "scripts/ci/docker_cache.py"


class DockerCacheContractTest(unittest.TestCase):
    def test_new_implementation_files_are_short(self):
        for path in (*OVERRIDE.values(), WRAPPER, LOCK, RUNNER):
            self.assertLessEqual(len(path.read_text(encoding="utf-8").splitlines()), 200)
        if os.name == "posix":
            for script in (WRAPPER, LOCK, RUNNER):
                self.assertTrue(script.stat().st_mode & stat.S_IXUSR)

    def test_webtop_runs_provisioning_from_the_mounted_workspace(self):
        linux = ROOT / "platforms/linux"
        workspace = "/config/workspace/katana"
        compose = (linux / "compose.yml").read_text(encoding="utf-8")
        launcher = (linux / "init.sh").read_text(encoding="utf-8")
        provision = (linux / "provision.sh").read_text(encoding="utf-8")
        self.assertIn(f"      - ../../:{workspace}\n", compose)
        self.assertIn(f"    bash {workspace}/platforms/linux/provision.sh\n", launcher)
        self.assertIn('source "$(dirname "$0")/provision_report.sh"', provision)
        self.assertTrue((linux / "provision_report.sh").is_file())

    def test_existing_compose_defaults_are_preserved(self):
        for name, path in BASE.items():
            source = path.read_text(encoding="utf-8")
            with self.subTest(platform=name):
                self.assertIn(":/app/target", source)
                self.assertIn("cargo-registry:/usr/local/cargo/registry", source)
                self.assertIn("io.katana.purpose: shared-ci-cache", source)

    def test_override_mounts_only_dependency_cache(self):
        for name, path in OVERRIDE.items():
            source = path.read_text(encoding="utf-8")
            with self.subTest(platform=name):
                self.assertIn("dependency-cache:/var/cache/katana-rust", source)
                self.assertIn("KATANA_DOCKER_CACHE_MODE: trusted", source)
                self.assertIn("RUSTC_WRAPPER: /app/scripts/ci/docker_cache_wrapper.sh", source)
                self.assertIn("name: ${KATANA_DOCKER_CACHE_VOLUME:?", source)
                self.assertIn("external: true", source)
                self.assertIn("SCCACHE_DIR: /var/cache/katana-rust/objects", source)
                self.assertNotIn("/app/target", source)

    def test_wrapper_caches_only_registry_library_crates(self):
        source = WRAPPER.read_text(encoding="utf-8")
        self.assertIn("KATANA_DOCKER_CACHE_MODE", source)
        self.assertIn('"$registry_root"/index.crates.io-*/*', source)
        self.assertIn("CARGO_PRIMARY_PACKAGE", source)
        self.assertIn("instrument-coverage", source)
        self.assertIn("sccache", source)

    def test_lock_serializes_servers_and_disables_cache_on_conflict(self):
        source = LOCK.read_text(encoding="utf-8")
        self.assertIn("flock -n 9", source)
        self.assertIn(".lock", source)
        self.assertIn("without shared cache", source)
        self.assertIn("unset KATANA_DOCKER_CACHE_MODE", source)
        self.assertIn("unset", source)
        self.assertIn("RUSTC_WORKSPACE_WRAPPER", source)

    def test_target_separation_and_shared_object_identity(self):
        for system, path in BASE.items():
            other = "linux" if system == "windows" else "windows"
            compose = path.read_text(encoding="utf-8")
            self.assertIn(f"katana-{system}-target:/app/target", compose)
            self.assertNotIn(f"katana-{other}-target", compose)
            if system == "windows":
                self.assertIn("cargo xwin check", compose)
        source = RUNNER.read_text(encoding="utf-8")
        self.assertIn('$(uname -m)-$(id -u)', source)
        self.assertIn('katana-rust-deps-v1-', source)
        self.assertNotIn('platform.machine()', source)


class ComposeSelection(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.scripts = self.root / "scripts" / "ci"
        self.scripts.mkdir(parents=True)
        shutil.copyfile(RUNNER, self.scripts / RUNNER.name)
        # 親のフックやコンパイラ設定を試験用の Git へ持ち込まない。
        self.env = {key: value for key, value in os.environ.items()
                    if not key.startswith(("GIT_", "KATANA_", "CARGO_", "RUSTC_"))
                    and key not in {"CI", "GITHUB_ACTIONS"}}
        self.git("init", "-q", "-b", "release/fixture")
        self.git("add", "scripts")
        self.git("-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "-c", "commit.gpgSign=false", "commit", "-qm", "fixture")

    def git(self, *args):
        subprocess.run(["git", *args], check=True, cwd=self.root, env=self.env, timeout=15)

    def select(self, system="linux", **values):
        # Windows の区切り文字を含む実引数を、表示用のエスケープと区別する。
        code = ("import json, sys; from docker_cache import compose_command; "
                "print(json.dumps(compose_command(sys.argv[1], ['service', 'cargo', 'test'])[0]))")
        return subprocess.run([sys.executable, "-B", "-c", code, system], cwd=self.scripts,
                              env=self.env | values, text=True, capture_output=True, timeout=15)

    def test_disabled_preserves_arguments_and_does_not_mount_cache(self):
        result = self.select()
        self.assertEqual(result.returncode, 0, result.stderr)
        base = self.root / "platforms" / "linux" / "ci" / "compose.yml"
        self.assertEqual(json.loads(result.stdout), [
            "docker", "compose", "-f", str(base), "run", "--rm", "service", "cargo", "test",
        ])

    def test_explicit_trust_selects_platform_override(self):
        for system in BASE:
            result = self.select(system, KATANA_DOCKER_CACHE_MODE="trusted",
                                 KATANA_DOCKER_CACHE_TRUSTED="1")
            self.assertEqual(result.returncode, 0, result.stderr)
            directory = self.root / "platforms" / system / "ci"
            self.assertEqual(json.loads(result.stdout), [
                "docker", "compose", "-f", str(directory / "compose.yml"),
                "-f", str(directory / "compose.cache.yml"), "run", "--rm", "service", "cargo", "test",
            ])

    def test_refuses_ambiguous_inputs_and_dirty_checkout(self):
        env = dict(KATANA_DOCKER_CACHE_MODE="trusted", KATANA_DOCKER_CACHE_TRUSTED="1")
        for key, value in (("KATANA_DOCKER_CACHE_TRUSTED", "0"), ("CI", "1"),
                           ("GITHUB_ACTIONS", "true"), ("RUSTC_WRAPPER", "/other"),
                           ("KATANA_DOCKER_CACHE_SIZE", "0G"), ("KATANA_DOCKER_CACHE_ARCH", "../bad")):
            with self.subTest(key=key):
                self.assertNotEqual(self.select(**(env | {key: value})).returncode, 0)
        (self.root / "untracked").touch()
        self.assertIn("clean checkout", self.select(**env).stderr)

    def test_rejects_detached_pr_checkout(self):
        self.git("switch", "-q", "--detach")
        result = self.select(KATANA_DOCKER_CACHE_MODE="trusted", KATANA_DOCKER_CACHE_TRUSTED="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("compose.cache.yml", result.stdout)


if __name__ == "__main__":
    unittest.main()
