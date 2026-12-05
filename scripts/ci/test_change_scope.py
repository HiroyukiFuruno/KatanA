"""Regression tests for the narrow CI change-scope classifications."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import textwrap
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[2]
SCOPE_SCRIPT = ROOT / ".github/scripts/check-docs-change-scope.sh"

BASE_DENY = """\
[advisories]
ignore = [
  { id = "RUSTSEC-2026-0194", reason = "old reason one" },
  { id = "RUSTSEC-2026-0195", reason = "old reason two" },
]

[licenses]
allow = ["MIT"]
"""


class ChangeScopeContractTests(unittest.TestCase):
    @staticmethod
    def audit_gate_script() -> str:
        workflow = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        job = workflow.split("  test:\n", 1)[1].split("\n  lint:\n", 1)[0]
        marker = "      - name: Verify audit gate\n"
        step = job.split(marker, 1)[1].split("\n      - ", 1)[0]
        lines = step.splitlines()
        run_index = lines.index("        run: |")
        body = []
        for line in lines[run_index + 1:]:
            if not line.startswith("          "):
                break
            body.append(line[10:])
        if not body:
            raise AssertionError("Verify audit gate has no run body")
        return textwrap.dedent("\n".join(body))

    def run_audit_gate(self, *, reason_only: str, scan_success: str, contract_success: str) -> subprocess.CompletedProcess[str]:
        environment = os.environ.copy()
        environment.update({
            "AUDIT_REASON_ONLY": reason_only,
            "AUDIT_REASON_SCAN_SUCCESS": scan_success,
            "SCOPE_CONTRACT_SUCCESS": contract_success,
        })
        return subprocess.run(
            ["bash", "-euo", "pipefail", "-c", self.audit_gate_script()],
            env=environment,
            capture_output=True,
            text=True,
        )

    def run_scope(self, head_deny: str, *, extra_change: str | None = None) -> str:
        scratch = os.environ.get("KATANA_SCRATCH_DIR")
        if not scratch:
            result = subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/with-scratch.py"), "--",
                 sys.executable, __file__, "--scope-fixture", json.dumps([head_deny, extra_change])],
                capture_output=True, text=True,
            )
            if result.returncode:
                raise RuntimeError(f"scope fixture failed: {result.stderr.strip()}")
            return result.stdout
        root = Path(tempfile.mkdtemp(prefix="katana-scope-", dir=scratch))
        (root / ".github/scripts").mkdir(parents=True)
        shutil.copy2(SCOPE_SCRIPT, root / ".github/scripts/check-docs-change-scope.sh")
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        subprocess.run(["git", "config", "user.name", "Fixture"], cwd=root, check=True)
        subprocess.run(["git", "config", "user.email", "fixture@example.invalid"], cwd=root, check=True)
        (root / "deny.toml").write_text(BASE_DENY, encoding="utf-8")
        subprocess.run(["git", "add", "."], cwd=root, check=True)
        subprocess.run(["git", "commit", "-qm", "base"], cwd=root, check=True)
        base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=root, check=True,
                              capture_output=True, text=True).stdout.strip()
        (root / "deny.toml").write_text(head_deny, encoding="utf-8")
        if extra_change is not None:
            (root / "README.md").write_text(extra_change, encoding="utf-8")
        subprocess.run(["git", "add", "."], cwd=root, check=True)
        subprocess.run(["git", "commit", "-qm", "head"], cwd=root, check=True)
        output = root / "github-output"
        environment = os.environ.copy()
        environment.update({
            "BASE_SHA": base,
            "GITHUB_OUTPUT": str(output),
            "PR_NUMBER": "0",
            "HEAD_REPOSITORY": "fixture/repo",
        })
        subprocess.run(["bash", str(root / ".github/scripts/check-docs-change-scope.sh")],
                       cwd=root, env=environment, check=True, capture_output=True, text=True)
        return output.read_text(encoding="utf-8") if output.exists() else ""

    def test_advisory_reasons_only_are_narrowly_classified(self):
        head = BASE_DENY.replace("old reason one", "new reason one").replace("old reason two", "new reason two")
        self.assertEqual(self.run_scope(head), "audit_reason_only=true\n")

    def test_id_change_is_full_scope(self):
        head = BASE_DENY.replace("RUSTSEC-2026-0194", "RUSTSEC-2026-0999")
        self.assertEqual(self.run_scope(head), "")

    def test_ignore_count_change_is_full_scope(self):
        head = BASE_DENY.replace("]\n\n[licenses]", ',\n  { id = "RUSTSEC-2026-0999", reason = "new" },\n]\n\n[licenses]', 1)
        self.assertEqual(self.run_scope(head), "")

    def test_reason_and_unrelated_value_change_is_full_scope(self):
        head = BASE_DENY.replace("old reason one", "new reason one").replace('allow = ["MIT"]', 'allow = ["MIT", "Apache-2.0"]')
        self.assertEqual(self.run_scope(head), "")

    def test_other_file_change_is_full_scope(self):
        head = BASE_DENY.replace("old reason one", "new reason one")
        self.assertEqual(self.run_scope(head, extra_change="not a reason-only change\n"), "")

    def test_malformed_toml_is_full_scope(self):
        self.assertEqual(self.run_scope('[advisories]\nignore = [\n'), "")

    def test_scratch_cleanup_failure_reports_retained_path(self):
        failure = subprocess.CompletedProcess([], 1, "", "Scratch cleanup refused for /tmp/retained")
        environment = dict(os.environ)
        environment.pop("KATANA_SCRATCH_DIR", None)
        with mock.patch.dict(os.environ, environment, clear=True), mock.patch("subprocess.run", return_value=failure):
            with self.assertRaisesRegex(RuntimeError, "/tmp/retained"):
                self.run_scope(BASE_DENY)

    def test_workflows_keep_product_skip_and_supply_chain_gate_separate(self):
        workflow = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        for path in ("deny.toml", ".github/scripts/check-docs-change-scope.sh",
                     "scripts/ci/check-supply-chain.sh", "scripts/ci/test_change_scope.py"):
            self.assertIn(f"      - '{path}'", workflow)
        self.assertIn("if: github.event_name == 'push' || (github.event_name == 'pull_request' && !github.event.pull_request.draft)", workflow)
        self.assertIn("github.event_name == 'pull_request' && github.event.pull_request.base.sha || github.event.before", workflow)
        self.assertIn("github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name || github.repository", workflow)
        self.assertIn("continue-on-error: true\n        shell: bash\n        env:\n          BASE_SHA:", workflow)
        self.assertIn("audit_reason_only:", workflow)
        self.assertIn("audit_reason_scan_success:", workflow)
        self.assertIn("scope_contract_success:", workflow)
        self.assertIn("python3 -B -m unittest scripts/ci/test_change_scope.py -v", workflow)
        self.assertIn("[[ \"$AUDIT_REASON_SCAN_SUCCESS\" == 'true' ]]", workflow)
        self.assertIn("needs.docs-scope.outputs.audit_reason_only == 'true' || needs.docs-scope.outputs.skip_product_checks != 'true'", workflow)
        install = workflow.split("      - name: Install cargo-deny\n", 1)[1].split("      - name: Check advisories", 1)[0]
        self.assertIn("if: needs.docs-scope.outputs.audit_reason_only != 'true'", install)
        self.assertIn("steps.docs_scope.outputs.audit_reason_only != 'true'", readiness)
        self.assertIn("name: Dependency Supply Chain", workflow)

    def test_required_jobs_keep_explicit_audit_failure_gate(self):
        workflow = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        self.assertIn("name: Test and Build (${{ matrix.os }})", workflow)
        self.assertIn("name: Dependency Supply Chain", workflow)
        self.assertIn("AUDIT_REASON_SCAN_SUCCESS: ${{ needs.docs-scope.outputs.audit_reason_scan_success }}", workflow)
        self.assertIn("[[ \"$SCOPE_CONTRACT_SUCCESS\" == 'true' ]]", workflow)
        self.assertIn("[[ \"$AUDIT_REASON_SCAN_SUCCESS\" == 'true' ]]", workflow)

    def test_product_render_steps_skip_reason_only_pushes(self):
        workflow = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        for step in ("Test screenshot harness contracts", "Run multi-format headless acceptance"):
            with self.subTest(step=step):
                section = workflow.split(f"      - name: {step}\n", 1)[1].split("\n      - ", 1)[0]
                condition = " ".join(line.strip() for line in section.splitlines()[:3])
                self.assertEqual(
                    condition,
                    "if: github.event_name == 'pull_request' && needs.docs-scope.outputs.skip_product_checks != 'true' || "
                    "github.event_name == 'push' && needs.docs-scope.outputs.skip_product_checks != 'true' || "
                    "(github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master')",
                )

    def test_audit_gate_behavior_is_fail_closed(self):
        for values in (
            {"reason_only": "true", "scan_success": "false", "contract_success": "true"},
            {"reason_only": "true", "scan_success": "", "contract_success": "true"},
            {"reason_only": "true", "scan_success": "true", "contract_success": "false"},
        ):
            with self.subTest(values=values):
                self.assertNotEqual(self.run_audit_gate(**values).returncode, 0)

        self.assertEqual(
            self.run_audit_gate(reason_only="true", scan_success="true", contract_success="true").returncode,
            0,
        )
        self.assertEqual(
            self.run_audit_gate(reason_only="false", scan_success="false", contract_success="true").returncode,
            0,
        )


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--scope-fixture":
        head_deny, extra_change = json.loads(sys.argv[2])
        print(ChangeScopeContractTests().run_scope(head_deny, extra_change=extra_change), end="")
    else:
        unittest.main(verbosity=2)
