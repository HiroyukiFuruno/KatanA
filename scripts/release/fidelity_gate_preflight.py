from __future__ import annotations

from fidelity_gate_fixtures import Path, SCRIPT, importlib, re, tempfile


class PreflightCases:
    def test_preflight_runs_self_test_and_binding_before_version_glob(self) -> None:
        preflight = SCRIPT.parents[2] / "scripts" / "release" / "preflight.sh"
        source = preflight.read_text(encoding="utf-8")
        helper = (preflight.parent / "prepare-evidence-python.sh").read_text(encoding="utf-8")
        bootstrap = 'bash scripts/release/prepare-evidence-python.sh'
        install = '"$environment/bin/python" -m pip install --disable-pip-version-check --only-binary=:all: -r scripts/release/evidence-requirements.txt'
        self_test = '"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/test-document-fidelity-release-gate.py'
        gate = '"$EVIDENCE_PYTHON_ENV/bin/python" scripts/release/check-document-fidelity-release-gate.py "$VERSION" "$TASK_GATE_MODE"'

        def verify_contract(preflight_source: str, helper_source: str) -> None:
            lines = preflight_source.splitlines()
            helper_lines = helper_source.splitlines()
            self.assertIn('EVIDENCE_PYTHON_ENV="tmp/release-evidence-python"', lines)
            self.assertIn('environment="tmp/release-evidence-python"', helper_lines)
            self.assertIn('set -euo pipefail', helper_lines)
            self.assertIn(install, helper_lines)
            self.assertLess(lines.index(bootstrap), lines.index(self_test))
            self.assertLess(lines.index(self_test), lines.index(gate))
            self.assertLess(lines.index(gate), next(i for i, line in enumerate(lines) if line.startswith("for CHANGE_DIR in")))

        verify_contract(source, helper)
        for bad_source, bad_helper in (
            (source.replace(bootstrap, "# " + bootstrap), helper),
            (source.replace(bootstrap, "TEMP_BOOTSTRAP", 1).replace(self_test, bootstrap, 1).replace("TEMP_BOOTSTRAP", self_test, 1), helper),
            (source, helper.replace(install, "# " + install)),
            (source, helper.replace("--only-binary=:all:", "")),
        ):
            with self.subTest(source=bad_source != source, helper=bad_helper != helper), self.assertRaises((AssertionError, ValueError)):
                verify_contract(bad_source, bad_helper)

    def test_preflight_evidence_environment_does_not_disable_cargo_sweep(self) -> None:
        repository = SCRIPT.parents[2]
        source = (repository / "scripts/release/preflight.sh").read_text(encoding="utf-8")
        match = re.search(r'^EVIDENCE_PYTHON_ENV="([^"]+)"$', source, re.MULTILINE)
        self.assertIsNotNone(match)
        relative = Path(match.group(1))
        scanner_spec = importlib.util.spec_from_file_location(
            "cargo_sweep_target", repository / "scripts/ci/cargo_sweep_target.py"
        )
        scanner = importlib.util.module_from_spec(scanner_spec)
        scanner_spec.loader.exec_module(scanner)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            profiles = [target / "debug", target / "release"]
            for profile in profiles:
                (profile / ".fingerprint").mkdir(parents=True)
            for child in ("bin", "include", "lib"):
                (root / relative / child).mkdir(parents=True)
            self.assertEqual(scanner.profile_directories(target), sorted(profiles))
            self.assertFalse((root / relative).is_relative_to(target))
