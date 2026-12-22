import datetime as dt
import importlib.util
import json
import sys
import unittest
import tomllib
from pathlib import Path
from unittest import mock

from test_zstd_advisory_policy import metadata as zstd_metadata, node as zstd_node
import zip_advisory_policy as zip_policy


ROOT = Path(__file__).parent
sys.path.insert(0, str(ROOT))
SPEC = importlib.util.spec_from_file_location("zip_overlay", ROOT / "zip_advisory_overlay.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def metadata(zip_version="0.6.6", parent="ironcalc", parent_version="0.8.3"):
    zip_id = f"registry+https://github.com/rust-lang/crates.io-index#zip@{zip_version}"
    parent_id = f"registry+https://github.com/rust-lang/crates.io-index#{parent}@{parent_version}"
    kdv_id = "registry+https://github.com/rust-lang/crates.io-index#katana-document-viewer@0.5.12"
    root_id = "path+file:///workspace#root@1.0.0"
    packages = [{"id": zip_id, "name": "zip", "version": zip_version,
                 "source": "registry+https://github.com/rust-lang/crates.io-index"},
                {"id": parent_id, "name": parent, "version": parent_version,
                 "source": "registry+https://github.com/rust-lang/crates.io-index"},
                {"id": kdv_id, "name": "katana-document-viewer", "version": "0.5.12",
                 "source": "registry+https://github.com/rust-lang/crates.io-index"},
                {"id": root_id, "name": "root", "version": "1.0.0", "source": None}]
    nodes = [{"id": zip_id, "deps": []},
             {"id": parent_id, "deps": [{"pkg": zip_id}]},
             {"id": kdv_id, "deps": [{"pkg": parent_id}]},
             {"id": root_id, "deps": [{"pkg": kdv_id}]}]
    return {"packages": packages, "workspace_members": [root_id], "resolve": {"nodes": nodes}}


def direct_workspace_zip_metadata(zip_version="9.1.2", parent="katana-core", parent_version="0.22.42"):
    repo_root = zip_policy.SAFE_ZIP_MANIFEST.parents[2]
    core_manifest = zip_policy.SAFE_ZIP_MANIFEST
    screenshot_manifest = repo_root / "scripts" / "screenshot" / "Cargo.toml"
    zip_id = f"registry+https://github.com/rust-lang/crates.io-index#zip@{zip_version}"
    parent_id = f"path+{core_manifest.parent.as_uri()}#{parent_version}"
    root_id = f"path+{screenshot_manifest.parent.as_uri()}#katana-screenshot@0.1.0"
    packages = [{"id": zip_id, "name": "zip", "version": zip_version,
                 "source": "registry+https://github.com/rust-lang/crates.io-index"},
                {"id": parent_id, "name": parent, "version": parent_version, "source": None,
                 "manifest_path": str(core_manifest)},
                {"id": root_id, "name": "katana-screenshot", "version": "0.1.0",
                 "source": None, "manifest_path": str(screenshot_manifest)}]
    nodes = [{"id": zip_id, "deps": []}, {"id": parent_id, "deps": [{"pkg": zip_id}]},
             {"id": root_id, "deps": [{"pkg": parent_id}]}]
    return {"packages": packages, "workspace_members": [root_id], "resolve": {"nodes": nodes}}
