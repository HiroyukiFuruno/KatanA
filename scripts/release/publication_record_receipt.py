from __future__ import annotations

from publication_record_fixtures import HostEvidenceError, Path, bundle, copy, file_digest, git, git_source_identity, json, os, records, shutil, tempfile, unittest


class RecordsReceiptTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.source, assets, manifests, self.raw, _ = bundle(self.root)
        self.canonical = self.root / "target/canonical"
        shutil.copytree(manifests, self.canonical / "manifests")
        public_assets = []
        downloaded = {}
        for index, path in enumerate(sorted(assets.iterdir())):
            digest = file_digest(path)
            url = f"https://github.com/{records.REPOSITORY}/releases/download/{records.TAG}/{path.name}"
            public_assets.append({"id": index + 1, "name": path.name, "size": path.stat().st_size,
                                  "digest": "sha256:" + digest, "browser_download_url": url,
                                  "updated_at": "2026-10-30T02:00:00Z"})
            downloaded[path.name] = {"asset_id": index + 1, "size": path.stat().st_size, "sha256": digest,
                                     "downloaded_at": "2026-10-30T03:00:00Z", "download_url": url}
        self.release = {"id": 10, "tag_name": records.TAG, "draft": False, "prerelease": False,
                        "published_at": "2026-10-30T01:00:00Z",
                        "html_url": f"https://github.com/{records.REPOSITORY}/releases/tag/{records.TAG}",
                        "assets": public_assets}
        self.receipt = {"schema": "katana-published-asset-identity-v1", "version": records.TAG,
                        "scope": "asset-identity-only", "document_qa": "not_evaluated",
                        "github_run_id": "123", "github_run_attempt": "2",
                        "provenance": git_source_identity(self.root, self.source), "release_id": 10,
                        "assets": downloaded, "controller_commit": self.source,
                        "build_manifests": {platform: {"path": filename, "sha256": file_digest(self.canonical / filename)}
                                            for platform, filename in records.MANIFESTS.items()}}

    def tearDown(self):
        self.temporary.cleanup()

    def verify(self, receipt=None, release=None):
        records.verify_receipt(self.root, self.receipt if receipt is None else receipt,
                               self.release if release is None else release, self.source, "123", "2", self.canonical)

    def test_actual_api_digest_and_each_raw_build_manifest_bind_identity(self):
        self.verify()
        for key, value in (("version", "v0.22.44"), ("github_run_id", "124"), ("github_run_attempt", "3"),
                           ("scope", "host-qa"), ("document_qa", "passed"), ("provenance", {}), ("release_id", 11)):
            receipt = copy.deepcopy(self.receipt)
            receipt[key] = value
            with self.subTest(field=key), self.assertRaises(HostEvidenceError):
                self.verify(receipt)
        for item in self.release["assets"]:
            for field, value in (("id", 999), ("size", 999), ("digest", "sha256:" + "0" * 64),
                                 ("browser_download_url", "https://example.invalid/asset")):
                release = copy.deepcopy(self.release)
                next(asset for asset in release["assets"] if asset["name"] == item["name"])[field] = value
                with self.subTest(asset=item["name"], field=field), self.assertRaises(HostEvidenceError):
                    self.verify(release=release)
        for platform, filename in records.MANIFESTS.items():
            receipt = copy.deepcopy(self.receipt)
            receipt["build_manifests"][platform]["path"] = "../../other.json"
            with self.subTest(platform=platform), self.assertRaises(HostEvidenceError):
                self.verify(receipt)
            path = self.canonical / filename
            raw = path.read_bytes()
            path.unlink()
            with self.assertRaises(HostEvidenceError):
                self.verify()
            path.write_bytes(raw)

    def test_raw_self_claim_and_different_production_controller_cannot_be_reused(self):
        filename = records.MANIFESTS["linux"]
        record = copy.deepcopy(self.raw["linux"])
        record["github_run_attempt"] = "1"
        (self.canonical / filename).write_text(json.dumps(record))
        receipt = copy.deepcopy(self.receipt)
        receipt["build_manifests"]["linux"]["sha256"] = file_digest(self.canonical / filename)
        with self.assertRaisesRegex(HostEvidenceError, "run/attempt"):
            self.verify(receipt)
        (self.root / "Cargo.toml").write_text('[workspace]\n[workspace.package]\nversion="0.22.46"\n')
        git(self.root, "add", "Cargo.toml")
        git(self.root, "commit", "-q", "-m", "Synthetic different production")
        receipt["controller_commit"] = git(self.root, "rev-parse", "HEAD")
        with self.assertRaisesRegex(HostEvidenceError, "different production"):
            self.verify(receipt)

    def test_successful_same_repo_readiness_artifact_is_required(self):
        metadata = {"id": 456, "run_attempt": 1, "path": records.READINESS_WORKFLOW,
                    "event": "workflow_run", "status": "completed", "conclusion": "success", "head_branch": "master",
                    "head_sha": self.source, "repository": {"full_name": records.REPOSITORY},
                    "head_repository": {"full_name": records.REPOSITORY}}
        for field, value in (("path", ".github/workflows/untrusted.yml"), ("event", "pull_request"),
                             ("conclusion", "failure"), ("head_repository", {"full_name": "other/repo"})):
            run = metadata | {field: value}
            def reader(endpoint):
                self.assertIn("release-readiness.yml/runs?event=workflow_run", endpoint)
                return {"workflow_runs": [run]}
            with self.subTest(field=field), self.assertRaisesRegex(HostEvidenceError, "canonical"):
                records.canonical_identity(self.root, self.source, self.canonical, reader)
        def no_artifact(endpoint):
            if "/workflows/" in endpoint:
                return {"workflow_runs": [metadata]}
            if "/jobs?" in endpoint:
                self.assertIn("/runs/456/attempts/1/jobs?", endpoint)
                return {"total_count": 1, "jobs": [{"name": "Verify published asset identity", "status": "completed", "conclusion": "success",
                                                    "run_id": 456, "run_attempt": 1, "head_sha": self.source}]}
            self.assertIn("/runs/456/artifacts?", endpoint)
            return {"total_count": 0, "artifacts": []}
        with self.assertRaisesRegex(HostEvidenceError, "canonical"):
            records.canonical_identity(self.root, self.source, self.canonical, no_artifact)

    def test_canonical_api_contract_downloads_only_trusted_identity_artifact(self):
        metadata = {"id": 456, "run_attempt": 2, "path": records.READINESS_WORKFLOW,
                    "event": "workflow_run", "status": "completed", "conclusion": "success", "head_branch": "master",
                    "head_sha": self.source, "repository": {"full_name": records.REPOSITORY},
                    "head_repository": {"full_name": records.REPOSITORY}}
        job = {"name": "Verify published asset identity", "status": "completed", "conclusion": "success",
               "run_id": 456, "run_attempt": 2, "head_sha": self.source}
        artifact = {"name": "published-asset-identity", "expired": False,
                    "workflow_run": {"id": 456, "head_sha": self.source}}
        def reader(endpoint):
            if "/workflows/" in endpoint:
                return {"workflow_runs": [metadata]}
            if "/jobs?" in endpoint:
                self.assertIn("/attempts/2/jobs?", endpoint)
                return {"total_count": 1, "jobs": [job]}
            return {"total_count": 1, "artifacts": [artifact]}
        (self.canonical / "publication-identity.json").write_text(json.dumps(self.receipt))
        binary = self.root / "target/bin/gh"
        binary.parent.mkdir()
        binary.write_text(f"#!{os.sys.executable}\nimport shutil,sys\n"
                          f"assert sys.argv[1:8] == ['run','download','456','--repo',{records.REPOSITORY!r},'--name','published-asset-identity']\n"
                          f"assert sys.argv[8] == '--dir'\nshutil.copytree({str(self.canonical)!r},sys.argv[9])\n")
        binary.chmod(0o755)
        old_path = os.environ["PATH"]
        try:
            os.environ["PATH"] = str(binary.parent) + os.pathsep + old_path
            destination = self.root / "target/downloaded-canonical"
            self.assertEqual(self.receipt, records.canonical_identity(self.root, self.source, destination, reader))
            job["run_attempt"] = 1
            with self.assertRaisesRegex(HostEvidenceError, "run/attempt/source"):
                records.canonical_identity(self.root, self.source, self.root / "target/rejected", reader)
        finally:
            os.environ["PATH"] = old_path
