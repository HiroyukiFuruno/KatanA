"""実際のワークフローと公開後記録の既定引数を、各検証器で照合する。"""

import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

from postpublication_source_binding import REPOSITORY
from publication_paths import validate_route
from v043_postpublication_scope import select_contract

ROOT = Path(__file__).resolve().parents[2]
OFFICIAL = "yukiyukiyukihiro/KatanA"


class PublicationCallerCases:
    def test_only_the_original_v47_receipt_uses_the_historical_owner(self):
        from document_host_publication import receipt_repository
        from v047_evidence_paths import HOST_RECEIPT

        original = (ROOT / HOST_RECEIPT).read_bytes()
        self.assertEqual(receipt_repository("v0.22.47", original), "HiroyukiFuruno/KatanA")
        self.assertEqual(receipt_repository("v0.22.47", original + b" "), OFFICIAL)
        self.assertEqual(receipt_repository("v0.22.42", original), OFFICIAL)

    def test_workflow_calls_admission_with_canonical_repository(self):
        workflow = (ROOT / ".github/workflows/release-readiness.yml").read_text()
        prefix = "python3 -B scripts/release/postpublication_run_admission.py "
        command, = [line.split(prefix)[1].split(')"')[0] for line in workflow.splitlines() if prefix in line]
        args = shlex.split(command)
        self.assertEqual(args[args.index("--repository") + 1], OFFICIAL)
        self.assertEqual(args[args.index("--version") + 1], "v0.22.42")
        # 実際のCLIで所有者検査を通った後、通信を始める前に不正なSHAで止める。
        result = subprocess.run([sys.executable, "-B", "scripts/release/postpublication_run_admission.py", *args],
                                cwd=ROOT, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 2)
        self.assertIn("--source must be a full lowercase 40-character commit", result.stderr)
        self.assertIn(f"repos/{OFFICIAL}/commits/v0.22.42", workflow)
        self.assertIn(f'gh run download "$build_run" --repo {OFFICIAL} ', workflow)

    def test_records_default_matches_each_exact_route(self):
        script = (ROOT / "scripts/release/check-pr-ready.sh").read_text()
        calls = re.findall(r'--repository "(\$\{KATANA_RELEASE_REPO:-[\w/-]+\})"', script)
        self.assertEqual(len(calls), 3)
        self.assertEqual(REPOSITORY, OFFICIAL)
        for patch, argument in zip((43, 44, 45, 46, 47), [*calls, calls[-1], calls[-1]], strict=True):
            version = f"0.22.{patch}"
            branch = f"release/v{version}-public-release-evidence"
            repository = subprocess.check_output(["bash", "-c", f'printf %s "{argument}"'],
                                                 env={"PATH": os.environ["PATH"]}, text=True)
            check = select_contract if patch <= 44 else validate_route
            with self.subTest(version=version):
                check(branch, version, repository)
                self.assertEqual(repository, OFFICIAL)
                for foreign in ("HiroyukiFuruno/KatanA", "owner/fork"):
                    with self.assertRaises(ValueError):
                        check(branch, version, foreign)
