from __future__ import annotations

from provenance_fixtures import ASSETS, HostEvidenceError, Path, TARGETS, copy, digest, json, manifest_metadata, module, patch, tempfile, unit_sha, unittest, verify_download_receipt, write_new


class PublicationMetadataBoundaryTests(unittest.TestCase):
    def test_v47_binding_is_explicit_and_other_versions_rejected(self):
        from document_host_publication import allowed_publication_version
        self.assertEqual(allowed_publication_version("v0.22.47"), "v0.22.47")
        self.assertEqual(allowed_publication_version("v0.22.42"), "v0.22.42")
        for version in ("v0.22.46", "v0.22.48", "0.22.47"):
            with self.subTest(version=version), self.assertRaises(HostEvidenceError):
                allowed_publication_version(version)

    def test_v47_download_rejects_unpublished_or_draft_before_downloading(self):
        recorder = module("_unit_v47_download_recorder", "record-published-artifact-download-v47.py")
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for release in ({}, {"tag_name": "v0.22.47", "draft": True, "published_at": "2026-01-01"}):
                with self.subTest(release=release), patch.object(recorder, "api", return_value=release), \
                     patch.object(recorder.subprocess, "run") as command, self.assertRaises(HostEvidenceError):
                    recorder.record(root, root / "new-download", root / "manifests")
                command.assert_not_called()

    def test_v47_receipt_requires_exact_tag_manifest_and_committed_version(self):
        from v047_evidence_paths import HOST_MANIFESTS, HOST_RECEIPT
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            receipt, bundle, source, records, path = self.fixture(root)
            path = root / HOST_RECEIPT
            path.parent.mkdir(parents=True)
            producer = root / "scripts/release/record-published-artifact-download-v47.py"
            producer.write_bytes(Path(__file__).with_name(producer.name).read_bytes())
            receipt["producer_sha256"] = digest(producer.read_bytes())
            old, new = "v0.22.42", "v0.22.47"
            old_dmg, new_dmg = "KatanA-Desktop-0.22.42.dmg", "KatanA-Desktop-0.22.47.dmg"
            receipt["assets"][new_dmg] = receipt["assets"].pop(old_dmg)
            for item in receipt["assets"].values():
                item["download_url"] = item["download_url"].replace(old, new).replace(old_dmg, new_dmg)
            receipt.update(tag=new, release_url=receipt["release_url"].replace(old, new))
            for platform, record in records.items():
                record["version"] = new
                if old_dmg in record["assets"]:
                    record["assets"][new_dmg] = record["assets"].pop(old_dmg)
                target = root / HOST_MANIFESTS[platform]
                target.write_text(json.dumps(record)+"\n")
                receipt["build_manifests"][platform]["path"] = HOST_MANIFESTS[platform]
                receipt["build_manifests"][platform]["sha256"] = digest(target.read_bytes())
            def verify():
                raw = (json.dumps(receipt)+"\n").encode()
                path.write_bytes(raw)
                verify_download_receipt(root, {"status": "published_macos_host_accepted", "receipt": {
                    "path": path.relative_to(root).as_posix(), "sha256": digest(raw)}}, source, bundle, new)
            with patch("published_git_source.git_workspace_version", return_value=new):
                verify()
                receipt["draft"] = True
                with self.assertRaises(HostEvidenceError):
                    verify()
                receipt["draft"] = False
                receipt["source_commit"] = "b"*40
                receipt["provenance"] = dict(receipt["provenance"], source_commit="b"*40)
                with self.assertRaises(HostEvidenceError):
                    verify()
                receipt["source_commit"] = source["source_commit"]
                receipt["provenance"] = source
            with patch("published_git_source.git_workspace_version", return_value=old), self.assertRaises(HostEvidenceError):
                verify()

    def fixture(self, root):
        source = {"source_commit": "a"*40, "source_tree_sha256": unit_sha("source"), "cargo_lock_sha256": unit_sha("lock"),
                  "published_dependencies": {}}
        assets = {name: {"asset_id": index+1, "size": 10, "sha256": unit_sha(name),
                         "downloaded_at": "2026-10-25T01:00:00+00:00",
                         "download_url": f"https://github.com/yukiyukiyukihiro/KatanA/releases/download/v0.22.42/{name}"}
                  for index, name in enumerate(sorted(set().union(*ASSETS.values())))}
        producer = root / "scripts/release/record-published-artifact-download.py"
        producer.parent.mkdir(parents=True)
        producer.write_bytes(Path(__file__).with_name(producer.name).read_bytes())
        evidence_dir = root / "openspec/changes/unit-only/evidence"
        refs, records = {}, {}
        for platform in ASSETS:
            value = {"schema": "katana-generated-asset-identity-v1", "version": "v0.22.42", "platform": platform,
                     "provenance": source, "github_run_id": "123", "github_run_attempt": "1",
                     "targets": {target: {"main_sha256": unit_sha("main"), "sidecar_sha256": unit_sha("worker")} for target in TARGETS[platform]},
                     "assets": {name: {key: assets[name][key] for key in ("sha256", "size")} for name in ASSETS[platform]}}
            path = evidence_dir / (platform+".json")
            ref = write_new(path, value)
            ref["path"] = path.relative_to(root).as_posix()
            refs[platform], records[platform] = ref, value
        receipt = {"schema": "katana-release-download-v1", "release_url": "https://github.com/yukiyukiyukihiro/KatanA/releases/tag/v0.22.42",
                   "release_id": 123, "tag": "v0.22.42", "draft": False, "published_at": "2026-10-25T00:00:00+00:00",
                   "source_commit": source["source_commit"], "provenance": source, "assets": assets,
                   "downloaded_macos": "KatanA-macOS.zip", "main_sha256": unit_sha("main"), "sidecar_sha256": unit_sha("worker"),
                   "build_manifests": refs, "producer_sha256": digest(producer.read_bytes())}
        bundle = {"main_sha256": unit_sha("main"), "sidecar_sha256": unit_sha("worker"), "archive_sha256": assets["KatanA-macOS.zip"]["sha256"]}
        return receipt, bundle, source, records, evidence_dir / "receipt.json"

    def validate(self, root, receipt, bundle, source, path):
        raw = (json.dumps(receipt)+"\n").encode()
        path.write_bytes(raw)
        verify_download_receipt(root, {"status": "published_macos_host_accepted",
                                      "receipt": {"path": path.relative_to(root).as_posix(), "sha256": digest(raw)}}, source, bundle)

    def test_canonical_KatanA_urls_pass_and_owner_repo_substitution_rejects(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            receipt, bundle, source, _, path = self.fixture(root)
            self.validate(root, receipt, bundle, source, path)
            for replacement in ("SomeoneElse/KatanA", "yukiyukiyukihiro/OtherRepo", "yukiyukiyukihiro/katana",
                                "HiroyukiFuruno/KatanA"):
                changed = copy.deepcopy(receipt)
                changed["release_url"] = changed["release_url"].replace("yukiyukiyukihiro/KatanA", replacement)
                with self.assertRaises(HostEvidenceError):
                    self.validate(root, changed, bundle, source, path)
                changed = copy.deepcopy(receipt)
                changed["assets"]["KatanA-macOS.zip"]["download_url"] = changed["assets"]["KatanA-macOS.zip"]["download_url"].replace("yukiyukiyukihiro/KatanA", replacement)
                with self.assertRaises(HostEvidenceError):
                    self.validate(root, changed, bundle, source, path)

    def test_each_of_five_assets_and_each_platform_manifest_is_required(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            receipt, bundle, source, records, path = self.fixture(root)
            for name in receipt["assets"]:
                changed = copy.deepcopy(receipt)
                changed["assets"].pop(name)
                with self.subTest(asset=name), self.assertRaises(HostEvidenceError):
                    self.validate(root, changed, bundle, source, path)
            for platform in ASSETS:
                changed = copy.deepcopy(receipt)
                changed["build_manifests"].pop(platform)
                with self.assertRaises(HostEvidenceError):
                    self.validate(root, changed, bundle, source, path)
                for name in ASSETS[platform]:
                    changed = copy.deepcopy(records[platform])
                    changed["assets"].pop(name)
                    with self.assertRaises(HostEvidenceError):
                        manifest_metadata(platform, changed, source)

    def test_candidate_wrong_source_or_payload_cannot_satisfy_final_release(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            receipt, bundle, source, _, path = self.fixture(root)
            mutations = [lambda value: value.update(draft=True), lambda value: value.update(tag="v0.22.43"),
                         lambda value: value.update(source_commit="b"*40),
                         lambda value: value["assets"]["KatanA-macOS.zip"].update(sha256=unit_sha("candidate-not-published")),
                         lambda value: value["assets"]["KatanA-macOS.zip"].update(downloaded_at="2026-10-24T00:00:00+00:00"),
                         lambda value: value.update(main_sha256=unit_sha("different-main"))]
            for mutate in mutations:
                changed = copy.deepcopy(receipt)
                mutate(changed)
                with self.assertRaises(HostEvidenceError):
                    self.validate(root, changed, bundle, source, path)
