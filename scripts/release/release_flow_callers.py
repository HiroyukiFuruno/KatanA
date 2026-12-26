"""実際のワークフローと公開後記録の既定引数を、各検証器で照合する。"""

import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
OFFICIAL = "yukiyukiyukihiro/KatanA"


class PublicationCallerCases:
    def test_only_the_original_v47_receipt_uses_the_historical_owner(self):
        from archived_publication import producer_digest, receipt_repository
        from v047_evidence_paths import HOST_RECEIPT

        original = (ROOT / HOST_RECEIPT).read_bytes()
        self.assertEqual(receipt_repository("v0.22.47", original), "HiroyukiFuruno/KatanA")
        self.assertEqual(receipt_repository("v0.22.47", original + b" "), OFFICIAL)
        self.assertEqual(receipt_repository("v0.22.42", original), OFFICIAL)
        self.assertNotEqual(producer_digest(ROOT, "v0.22.47", original),
                            producer_digest(ROOT, "v0.22.47", original + b" "))

    def test_archived_host_matches_original_and_renamed_public_assets(self):
        import json
        import shutil
        import tempfile
        from archived_publication import read_identity
        from document_host_publication import verify_download_receipt
        from publication_receipts import MANIFESTS, verify_v47_host_binding
        from v047_evidence_paths import HOST_ACCEPTANCE, HOST_BUNDLE, HOST_RECEIPT, ROOT as evidence

        directory = ROOT / evidence
        identity = read_identity(directory / "publication-identity.json")
        host = json.loads((ROOT / HOST_RECEIPT).read_bytes())
        acceptance = json.loads((ROOT / HOST_ACCEPTANCE).read_bytes())
        bundle = json.loads((ROOT / HOST_BUNDLE).read_bytes())
        verify_download_receipt(ROOT, acceptance["publication"], host["provenance"], bundle, "v0.22.47")
        args = ROOT, {"id": host["release_id"]}, host["source_commit"], str(identity["github_run_id"]), str(identity["github_run_attempt"])
        verify_v47_host_binding(*args, directory)
        with tempfile.TemporaryDirectory() as tmp:
            current = Path(tmp)
            for name in MANIFESTS.values():
                (current / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(directory / name, current / name)
            record = current / "publication-identity.json"
            record.write_text(json.dumps(identity))
            verify_v47_host_binding(*args, current)
            for changed in ((directory / record.name).read_bytes() + b" ",
                            json.dumps(identity).replace(OFFICIAL, "other/fork").encode()):
                record.write_bytes(changed)
                with self.assertRaisesRegex(ValueError, "host download differs"):
                    verify_v47_host_binding(*args, current)

    def test_archived_identity_url_mapping_requires_exact_original_bytes(self):
        import tempfile
        from archived_publication import read_identity

        for tag in ("v0.22.45", "v0.22.46", "v0.22.47"):
            path = ROOT / "evidence/releases" / tag / "publication-identity.json"
            with self.subTest(tag=tag), tempfile.TemporaryDirectory() as tmp:
                for name, asset in read_identity(path)["assets"].items():
                    self.assertEqual(asset["download_url"], f"https://github.com/{OFFICIAL}/releases/download/{tag}/{name}")
                altered = Path(tmp) / path.name
                altered.write_bytes(path.read_bytes() + b" ")
                for asset in read_identity(altered)["assets"].values():
                    self.assertNotIn(OFFICIAL, asset["download_url"])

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
        from postpublication_source_binding import REPOSITORY
        from publication_paths import validate_route
        from v043_postpublication_scope import select_contract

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
