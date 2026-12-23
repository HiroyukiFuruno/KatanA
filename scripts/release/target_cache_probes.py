from __future__ import annotations

from target_cache_fixtures import MAX_VERSION_BYTES, ROOT, _cache_key, _environment, _fixture, _version, build_cache_key, cache_identity, json, mock, subprocess, sys


class ProbesCases:
    def test_actual_tool_versions_change_key(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        script = root / "version_child.py"
        script.write_text("import sys\nprint(sys.argv[1])\n", encoding="utf-8")
        first = _version([sys.executable, str(script), "rustc-1.90"], root, _environment(root))
        second = _version([sys.executable, str(script), "rustc-1.91"], root, _environment(root))
        self.assertNotEqual(first, second)
        self.assertNotEqual(_cache_key({"toolchain": {"rustc": first, "cargo": "cargo-1"}}),
                            _cache_key({"toolchain": {"rustc": second, "cargo": "cargo-1"}}))
        self.assertNotEqual(_cache_key({"toolchain": {"rustc": first, "cargo": "cargo-1"}}),
                            _cache_key({"toolchain": {"rustc": first, "cargo": "cargo-2"}}))

    def test_llvm_home_binds_clang_cl_version_without_raw_path(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root) | {"LLVM_HOME": str(root)}
        real_version = _version

        def observed_version(command, command_root, command_environment):
            if command[-1] == "--version" and command[0].endswith("clang-cl.exe"):
                self.assertEqual(command[0], str(root / "bin" / "clang-cl.exe"))
                return f"clang version 22.1.8\nInstalledDir: {root / 'bin'}"
            return real_version(command, command_root, command_environment)

        with mock.patch("windows_target_cache_identity._version", side_effect=observed_version):
            result = cache_identity(root, environment, "dev", (), ("workspace",), diagnostic_payload=True)
        self.assertTrue(result["cache_eligible"])
        self.assertIn("clang-cl", result["inputs"]["toolchain"])
        self.assertNotIn(str(root), json.dumps(result))
        with mock.patch("windows_target_cache_identity._version", side_effect=observed_version):
            first = build_cache_key(root, environment, "dev", (), ("workspace",))

        def same_version_different_path(command, command_root, command_environment):
            if command[-1] == "--version" and command[0].endswith("clang-cl.exe"):
                return f"clang version 22.1.8\nInstalledDir: {root / 'other-bin'}"
            return real_version(command, command_root, command_environment)

        with mock.patch("windows_target_cache_identity._version", side_effect=same_version_different_path):
            same_version = build_cache_key(root, environment, "dev", (), ("workspace",))
        self.assertEqual(first, same_version)

        def changed_version(command, command_root, command_environment):
            if command[-1] == "--version" and command[0].endswith("clang-cl.exe"):
                self.assertEqual(command[0], str(root / "bin" / "clang-cl.exe"))
                return f"clang version 22.1.9\nInstalledDir: {root / 'other-bin'}"
            return real_version(command, command_root, command_environment)

        with mock.patch("windows_target_cache_identity._version", side_effect=changed_version):
            second = build_cache_key(root, environment, "dev", (), ("workspace",))
        self.assertNotEqual(first, second)
        def installed_dir_only(command, command_root, command_environment):
            if command[-1] == "--version" and command[0].endswith("clang-cl.exe"):
                return f"InstalledDir: {root / 'bin'}"
            return real_version(command, command_root, command_environment)

        with mock.patch("windows_target_cache_identity._version", side_effect=installed_dir_only):
            self.assertFalse(cache_identity(root, environment, "dev", (), ("workspace",))["cache_eligible"])
        missing = {**environment, "LLVM_HOME": str(root / "missing")}
        self.assertFalse(cache_identity(root, missing, "dev", (), ("workspace",))["cache_eligible"])

    def test_cli_emits_only_a_digest_at_the_github_output_boundary(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        environment = _environment(root)
        script = ROOT / "scripts/ci/windows_target_cache_identity.py"
        output = root / "github-output"
        result = subprocess.run([sys.executable, str(script), "--repo", str(root),
                                 "--profile", "dev", "--feature", "external-fixture",
                                 "--selection", "workspace", "--github-output", str(output)], cwd=ROOT, env=environment,
                                capture_output=True, text=True, check=True)
        payload = json.loads(result.stdout)
        self.assertTrue(payload["cache_eligible"])
        self.assertRegex(payload["key"], r"^windows-target-v1-[0-9a-f]{64}$")
        self.assertNotIn(str(root), result.stdout)
        self.assertEqual(output.read_text(encoding="utf-8"),
                         f"cache_eligible=true\ncache_key={payload['key']}\n")

    def test_invalid_cli_input_returns_fresh_fallback_without_key(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        script = ROOT / "scripts/ci/windows_target_cache_identity.py"
        output = root / "github-output"
        result = subprocess.run([sys.executable, str(script), "--repo", str(root),
                                 "--profile", "dev", "--github-output", str(output)], cwd=ROOT,
                                env={**_environment(root), "CARGO_UNKNOWN_OPTION": "secret"},
                                capture_output=True, text=True, check=True)
        self.assertEqual(json.loads(result.stdout)["cache_eligible"], False)
        self.assertEqual(json.loads(result.stdout)["key"], "")
        self.assertNotIn(str(root), result.stdout)
        self.assertEqual(output.read_text(encoding="utf-8"), "cache_eligible=false\ncache_key=\n")

    def test_tool_failure_and_oversize_output_are_bounded(self):
        temporary, root = _fixture()
        self.addCleanup(temporary.cleanup)
        missing = root / "missing-tool"
        with self.assertRaises(ValueError):
            _version([str(missing)], root, _environment(root))
        noisy = root / "noisy.py"
        noisy.write_text("print('x' * 70000)\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            _version([sys.executable, str(noisy)], root, _environment(root))
        noisy.write_text("import sys\nsys.stderr.write('x' * 70000)\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            _version([sys.executable, str(noisy)], root, _environment(root))
        self.assertEqual(MAX_VERSION_BYTES, 65536)
