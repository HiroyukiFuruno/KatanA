from __future__ import annotations

from publication_47_fixtures import HOST_MANIFESTS, HOST_RECEIPT, HostEvidenceError, Path, VERSION, assets_for, bundle, copy, file_digest, git_source_identity, json, records, shutil, tempfile, unittest


class Publication47ReceiptTests(unittest.TestCase):
    def test_host_binding_requires_admitted_release_assets_and_all_manifests(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, assets, manifests, builds, _ = bundle(root, "v0.22.47")
            canonical = root / "canonical"
            shutil.copytree(manifests, canonical / "manifests")
            payload_names = set().union(*assets_for("v0.22.47").values())
            all_names = payload_names | {"checksums.txt"}
            asset_records = {path.name: {"asset_id": index + 1, "size": path.stat().st_size,
                             "sha256": file_digest(path), "download_url": "https://example.invalid/" + path.name}
                             for index, path in enumerate(sorted(assets.iterdir())) if path.name in all_names}
            identity = {"release_id": 10, "assets": asset_records}
            (canonical / "publication-identity.json").write_text(json.dumps(identity), encoding="utf-8")
            host_assets = {name: item for name, item in asset_records.items() if name in payload_names}
            host = {"source_commit": source, "release_id": 10, "assets": host_assets}
            (root / HOST_RECEIPT).parent.mkdir(parents=True)
            (root / HOST_RECEIPT).write_text(json.dumps(host), encoding="utf-8")
            for platform, name in HOST_MANIFESTS.items():
                (root / name).write_text(json.dumps(builds[platform]), encoding="utf-8")
            records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)

            def write_host(value):
                (root / HOST_RECEIPT).write_text(json.dumps(value), encoding="utf-8")

            def write_identity(value):
                (canonical / "publication-identity.json").write_text(json.dumps(value), encoding="utf-8")

            for invalid_assets in (
                    {name: item for name, item in host_assets.items() if name != min(payload_names)},
                    {**host_assets, "unexpected.zip": next(iter(host_assets.values()))},
                    {**host_assets, "checksums.txt": asset_records["checksums.txt"]}):
                with self.subTest(host_assets=set(invalid_assets)):
                    write_host({**host, "assets": invalid_assets})
                    with self.assertRaisesRegex(HostEvidenceError, "host payload asset set"):
                        records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            write_host(host)
            for invalid_assets in (
                    {name: item for name, item in asset_records.items() if name != "checksums.txt"},
                    {name: item for name, item in asset_records.items() if name != min(payload_names)},
                    {**asset_records, "unexpected.zip": next(iter(asset_records.values()))}):
                with self.subTest(canonical_assets=set(invalid_assets)):
                    write_identity({**identity, "assets": invalid_assets})
                    with self.assertRaisesRegex(HostEvidenceError, "canonical asset set"):
                        records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            write_identity(identity)
            for field in ("asset_id", "size", "sha256", "download_url"):
                changed_host = copy.deepcopy(host)
                descriptor = changed_host["assets"][next(iter(changed_host["assets"]))]
                descriptor[field] = "https://invalid.example/changed" if field == "download_url" else 0
                with self.subTest(descriptor=field):
                    write_host(changed_host)
                    with self.assertRaisesRegex(HostEvidenceError, "public asset"):
                        records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            write_host(host)
            changed_source = {**host, "source_commit": "0" * 40}
            write_host(changed_source)
            with self.assertRaisesRegex(HostEvidenceError, "public release"):
                records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            write_host(host)
            for platform, manifest_path in HOST_MANIFESTS.items():
                changed_run = copy.deepcopy(builds[platform])
                changed_run["github_run_attempt"] = "1"
                (root / manifest_path).write_text(json.dumps(changed_run), encoding="utf-8")
                canonical_manifest = canonical / records.MANIFESTS[platform]
                canonical_manifest.write_text(json.dumps(changed_run), encoding="utf-8")
                with self.subTest(manifest_run=platform):
                    with self.assertRaisesRegex(HostEvidenceError, "run or attempt"):
                        records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
                (root / manifest_path).write_text(json.dumps(builds[platform]), encoding="utf-8")
                canonical_manifest.write_text(json.dumps(builds[platform]), encoding="utf-8")
            with self.assertRaisesRegex(HostEvidenceError, "run or attempt"):
                records.verify_v47_host_binding(root, {"id": 10}, source, "123", "1", canonical)
            changed_host = copy.deepcopy(host)
            changed_host["assets"][next(iter(changed_host["assets"]))]["sha256"] = "0" * 64
            (root / HOST_RECEIPT).write_text(json.dumps(changed_host), encoding="utf-8")
            with self.assertRaisesRegex(HostEvidenceError, "public asset"):
                records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            (root / HOST_RECEIPT).write_text(json.dumps(host), encoding="utf-8")
            changed_manifest = copy.deepcopy(builds["windows"])
            changed_manifest["provenance"]["source_commit"] = "0" * 40
            (root / HOST_MANIFESTS["windows"]).write_text(json.dumps(changed_manifest), encoding="utf-8")
            with self.assertRaisesRegex(HostEvidenceError, "build manifest"):
                records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)
            (root / HOST_MANIFESTS["windows"]).write_text(json.dumps(builds["windows"]), encoding="utf-8")
            host["release_id"] = 11
            (root / HOST_RECEIPT).write_text(json.dumps(host), encoding="utf-8")
            with self.assertRaisesRegex(HostEvidenceError, "public release"):
                records.verify_v47_host_binding(root, {"id": 10}, source, "123", "2", canonical)

    def test_all_three_platform_manifests_bind_to_v47_public_assets(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, assets, manifests, _, _ = bundle(root, "v0.22.47")
            canonical = root / "canonical"
            shutil.copytree(manifests, canonical / "manifests")
            public, downloaded = [], {}
            for index, path in enumerate(sorted(assets.iterdir())):
                digest = file_digest(path)
                url = f"https://github.com/{records.REPOSITORY}/releases/download/v0.22.47/{path.name}"
                public.append({"id": index + 1, "name": path.name, "size": path.stat().st_size,
                               "digest": "sha256:" + digest, "browser_download_url": url})
                downloaded[path.name] = {"asset_id": index + 1, "size": path.stat().st_size,
                                         "sha256": digest, "downloaded_at": "2026-11-01T03:00:00Z",
                                         "download_url": url}
            release = {"id": 10, "tag_name": "v0.22.47", "draft": False, "prerelease": False,
                       "published_at": "2026-11-01T01:00:00Z",
                       "html_url": f"https://github.com/{records.REPOSITORY}/releases/tag/v0.22.47",
                       "assets": public}
            receipt = {"schema": "katana-published-asset-identity-v1", "version": "v0.22.47",
                       "scope": "asset-identity-only", "document_qa": "not_evaluated",
                       "github_run_id": "123", "github_run_attempt": "2",
                       "provenance": git_source_identity(root, source), "release_id": 10,
                       "assets": downloaded, "controller_commit": source,
                       "build_manifests": {platform: {"path": filename, "sha256": file_digest(canonical / filename)}
                                           for platform, filename in records.MANIFESTS.items()}}
            records.verify_receipt(root, receipt, release, source, "123", "2", canonical, VERSION)
            with self.assertRaises(HostEvidenceError):
                records.verify_receipt(root, receipt, release, source, "123", "2", canonical, "0.22.45")
            for platform in records.MANIFESTS:
                altered = copy.deepcopy(receipt)
                altered["build_manifests"][platform]["sha256"] = "0" * 64
                with self.subTest(platform=platform), self.assertRaises(HostEvidenceError):
                    records.verify_receipt(root, altered, release, source, "123", "2", canonical, VERSION)
