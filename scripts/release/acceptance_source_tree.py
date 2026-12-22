from __future__ import annotations

from acceptance_fixtures import MODULE, Path, json, mock, os, subprocess, tempfile


class SourceTreeCases:
    def test_source_paths_use_fixture_git_metadata_not_inherited_caller(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            caller = root / "caller"
            caller.mkdir()
            metadata = root / "caller-metadata"
            clean_environment = {
                key: value for key, value in os.environ.items() if not key.startswith("GIT_")
            }
            subprocess.run(
                ["git", "init", "--separate-git-dir", str(metadata), "-q", str(caller)],
                check=True,
                env=clean_environment,
            )
            caller_source = caller / "crates" / "caller.rs"
            caller_source.parent.mkdir()
            caller_source.write_text("pub fn caller() {}\n", encoding="utf-8")
            subprocess.run(
                ["git", "-C", str(caller), "add", "crates/caller.rs"],
                check=True,
                env=clean_environment,
            )
            config = metadata / "config"
            before_config = config.read_bytes()
            before_status = subprocess.run(
                ["git", "-C", str(caller), "status", "--porcelain=v1"],
                check=True,
                capture_output=True,
                env=clean_environment,
            ).stdout
            inherited = {
                "GIT_DIR": str(metadata),
                "GIT_WORK_TREE": str(caller),
                "GIT_COMMON_DIR": str(metadata),
            }
            with mock.patch.dict(os.environ, {**clean_environment, **inherited}, clear=True):
                with self.repository() as fixture_dir:
                    fixture = Path(fixture_dir)
                    fixture_source = fixture / "crates" / "source.rs"
                    enumerated = MODULE.source_paths(fixture)
            after_status = subprocess.run(
                ["git", "-C", str(caller), "status", "--porcelain=v1"],
                check=True,
                capture_output=True,
                env=clean_environment,
            ).stdout
            self.assertEqual(config.read_bytes(), before_config)
            self.assertEqual(after_status, before_status)
            self.assertIn(fixture_source, enumerated)
            self.assertTrue(all(path.is_relative_to(fixture) for path in enumerated))
            self.assertNotIn(caller_source, enumerated)

    def repository(self) -> tempfile.TemporaryDirectory[str]:
        directory = tempfile.TemporaryDirectory()
        root = Path(directory.name)
        (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
        (root / "crates").mkdir()
        (root / "crates" / "source.rs").write_text("pub fn source() {}\n", encoding="utf-8")
        lock = """[[package]]
name = "katana-document-viewer"
version = "0.5.7"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "katana-render-runtime"
version = "0.4.21"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "katana-ui-core"
version = "0.3.17"
source = "registry+https://github.com/rust-lang/crates.io-index"
"""
        (root / "Cargo.lock").write_text(lock, encoding="utf-8")
        subprocess.run(
            ["git", "-C", str(root), "init", "-q"],
            check=True,
            env=MODULE.git_environment(),
        )
        contracts = root / "scripts/release/document-fidelity-contracts"
        contracts.mkdir(parents=True)
        artifacts = root / "evidence-artifacts"
        artifacts.mkdir()
        html_geometry = {"sticky_toc": {"x": 0, "y": 0, "width": 240, "height": 900}, "main": {"x": 240, "y": 0, "width": 1040, "height": 900}, "visible_section": {"x": 240, "y": 0, "width": 1040, "height": 900}}
        for filename in ("html-reference.json", "html-measured.json"):
            (artifacts / filename).write_text(json.dumps({"input_sha256": MODULE.ORIGINAL_HTML_SHA256, "geometry": html_geometry}), encoding="utf-8")
        (contracts / "html-v0.22.42.json").write_text(json.dumps({
            "input_sha256": MODULE.ORIGINAL_HTML_SHA256,
            "reference_sha256": MODULE.sha256_bytes((artifacts / "html-reference.json").read_bytes()),
            "reference_renderer": "chromeHTML",
            "viewport": {"width": 1280, "height": 900},
            "reference_artifact": "evidence-artifacts/html-reference.json", "geometry": {target: {"reference": rect, "tolerance": 1} for target, rect in {
                "sticky_toc": {"x": 0, "y": 0, "width": 240, "height": 900},
                "main": {"x": 240, "y": 0, "width": 1040, "height": 900},
                "visible_section": {"x": 240, "y": 0, "width": 1040, "height": 900},
            }.items()},
        }), encoding="utf-8")
        for index, input_sha in enumerate(MODULE.SUPPLIED_OFFICE_FIXTURES):
            for filename in (f"office-{index}-reference.json", f"office-{index}-measured.json"):
                (artifacts / filename).write_text(json.dumps({"input_sha256": input_sha, "geometry": {"synthetic-element": {"x": 0, "y": 0, "width": 10, "height": 10}}}), encoding="utf-8")
            (contracts / f"office-v0.22.42-{index}.json").write_text(json.dumps({
                "input_sha256": input_sha, "reference_sha256": MODULE.sha256_bytes((artifacts / f"office-{index}-reference.json").read_bytes()),
                "reference_renderer": "sourceOffice", "viewport": {"width": 1280, "height": 900},
                "reference_artifact": f"evidence-artifacts/office-{index}-reference.json",
                "missing_elements_tolerance": 0,
                "geometry": {"synthetic-element": {"reference": {"x": 0, "y": 0, "width": 10, "height": 10}, "tolerance": 1}},
            }), encoding="utf-8")
        subprocess.run(["git", "-C", str(root), "add", "-f", str(contracts)], check=True, env=MODULE.git_environment())
        return directory
