from __future__ import annotations

from zip_advisory_fixtures import MODULE, ROOT, direct_workspace_zip_metadata, json, metadata, mock


class ManifestCases:
    def test_safe_direct_zip_edge_requires_local_manifest_and_reachable_route(self):
        for approved in (
            {"zip_version": "9.1.2", "parent_version": "0.22.42"},
            {"zip_version": "9.1.3", "parent_version": "0.22.43"},
            {"zip_version": "9.1.3", "parent_version": "0.22.44"},
            {"zip_version": "9.1.3", "parent_version": "0.22.45"},
            {"zip_version": "9.2.0", "parent_version": "0.22.45"},
            {"zip_version": "9.2.0", "parent_version": "0.22.46"},
            {"zip_version": "9.2.1", "parent_version": "0.22.47"},
            {"zip_version": "9.2.2", "parent_version": "0.22.47"},
        ):
            with self.subTest(approved=approved):
                git_parent = direct_workspace_zip_metadata(**approved)
                next(package for package in git_parent["packages"] if package["name"] == "katana-core")["source"] = (
                    "git+https://example.invalid/katana-core")
                wrong_zip_source = direct_workspace_zip_metadata(**approved)
                next(package for package in wrong_zip_source["packages"] if package["name"] == "zip")["source"] = (
                    "git+https://example.invalid/zip")
                other_path = direct_workspace_zip_metadata(**approved)
                next(package for package in other_path["packages"] if package["name"] == "katana-core")["manifest_path"] = (
                    "/workspace/fork/crates/katana-core/Cargo.toml")
                orphaned = direct_workspace_zip_metadata(**approved)
                root_id = next(package["id"] for package in orphaned["packages"]
                               if package["name"] == "katana-screenshot")
                next(node for node in orphaned["resolve"]["nodes"]
                     if node["id"] == root_id)["deps"] = []
                for fixture in (git_parent, wrong_zip_source, other_path, orphaned):
                    with self.subTest(fixture=fixture["packages"]):
                        with self.assertRaises(ValueError):
                            MODULE.validate_metadata(fixture)

    def test_new_direct_parent_is_rejected(self):
        for fixture in (metadata(parent="new-parent"), metadata(parent_version="0.8.4")):
            with self.subTest(packages=fixture["packages"]):
                with self.assertRaises(ValueError):
                    MODULE.validate_metadata(fixture)

    def test_missing_metadata_is_rejected(self):
        with self.assertRaises(ValueError):
            MODULE.validate_metadata({"packages": [], "resolve": {"nodes": []}})

    def test_cargo_deny_failure_exit_is_preserved(self):
        metadata_result = mock.Mock(returncode=0, stdout=json.dumps(metadata()), stderr="")
        deny_result = mock.Mock(returncode=17)
        with mock.patch.object(MODULE.subprocess, "run", side_effect=[metadata_result, deny_result]):
            self.assertEqual(MODULE.run("cargo-deny", ROOT / "../../deny.toml", [ROOT / "Cargo.toml"]), 17)

    def test_unknown_dependency_node_is_rejected(self):
        fixture = metadata()
        fixture["resolve"]["nodes"][1]["deps"][0]["pkg"] = "missing"
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_duplicate_package_id_is_rejected(self):
        fixture = metadata()
        fixture["packages"].append(dict(fixture["packages"][0]))
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_wrong_zip_source_is_rejected(self):
        fixture = metadata()
        fixture["packages"][0]["source"] = "git+https://example.invalid/zip"
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_spoof_parent_source_is_rejected(self):
        fixture = metadata()
        fixture["packages"][1]["source"] = "git+https://example.invalid/parent"
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_missing_dependency_node_is_rejected(self):
        fixture = metadata()
        fixture["packages"].append({"id": "registry+https://example/unused", "name": "unused", "version": "1.0.0"})
        fixture["resolve"]["nodes"][2]["deps"].append({"pkg": "registry+https://example/unused"})
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_rogue_workspace_route_bypassing_kdv_is_rejected(self):
        fixture = metadata()
        rogue_id = "path+file:///workspace#rogue@1.0.0"
        fixture["packages"].append({"id": rogue_id, "name": "rogue", "version": "1.0.0", "source": None})
        fixture["workspace_members"].append(rogue_id)
        fixture["resolve"]["nodes"].append({"id": rogue_id, "deps": [{"pkg": fixture["resolve"]["nodes"][0]["id"]}]})
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_old_zip_direct_workspace_root_is_rejected(self):
        fixture = metadata()
        fixture["workspace_members"].append(fixture["resolve"]["nodes"][0]["id"])
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_orphaned_old_zip_parent_chain_is_rejected(self):
        fixture = metadata()
        fixture["resolve"]["nodes"][2]["deps"] = []
        with self.assertRaises(ValueError):
            MODULE.validate_metadata(fixture)

    def test_wrong_section_is_rejected(self):
        with self.assertRaises(ValueError):
            MODULE.overlay_config("[graph]\nignore = []\n[advisories]\nunused = true\n")

    def test_overlay_preserves_other_sections_and_source(self):
        source = "[graph]\ntargets = []\n[advisories]\nignore = [\n]\n[licenses]\nallow = [\"MIT\"]\n"
        result = MODULE.overlay_config(source)
        self.assertIn("[graph]\ntargets = []", result)
        self.assertIn("[licenses]\nallow = [\"MIT\"]", result)
        self.assertEqual(source, "[graph]\ntargets = []\n[advisories]\nignore = [\n]\n[licenses]\nallow = [\"MIT\"]\n")

    def test_checked_in_deny_source_is_unchanged(self):
        deny = ROOT / "../../deny.toml"
        before = deny.read_bytes()
        MODULE.overlay_config(deny.read_text(encoding="utf-8"))
        self.assertEqual(before, deny.read_bytes())
