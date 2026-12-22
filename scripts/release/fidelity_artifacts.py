from __future__ import annotations

import io
import json
import math
import ntpath
import subprocess
import warnings
from pathlib import Path
from typing import Any
from fidelity_geometry import require_positive_finite_number, require_viewport
from fidelity_repository import git_environment
from fidelity_schema import fail, require_sha256, sha256_bytes


def require_tracked_contract(root: Path, path: Path, name: str) -> None:
    current = root
    for part in path.parts:
        current = current / part
        if current.is_symlink():
            fail(f"{name}.contract must not use symbolic links")
    result = subprocess.run(
        ["git", "-C", str(root), "ls-files", "--error-unmatch", "--", path.as_posix()],
        check=False,
        capture_output=True,
        env=git_environment(),
    )
    if result.returncode != 0:
        fail(f"{name}.contract must be a versioned reference contract")


def load_contract(root: Path, value: object, name: str) -> dict[str, Any]:
    if not isinstance(value, str) or not value:
        fail(f"{name}.contract must be a relative contract path")
    contract_path = Path(value)
    if contract_path.is_absolute() or ".." in contract_path.parts or contract_path.suffix != ".json":
        fail(f"{name}.contract must be a normalized JSON path without traversal")
    contracts_root = (root / "scripts" / "release" / "document-fidelity-contracts").resolve()
    if not contracts_root.is_relative_to(root.resolve()):
        fail("contract directory escapes the repository root")
    path = root / contract_path
    try:
        resolved = path.resolve(strict=True)
    except OSError as error:
        fail(f"{name}.contract cannot be read: {error}")
    if not resolved.is_relative_to(contracts_root):
        fail(f"{name}.contract must stay inside the contract directory")
    require_tracked_contract(root, contract_path, name)
    try:
        raw = resolved.read_bytes()
        contract = json.loads(raw)
    except (OSError, ValueError) as error:
        fail(f"{name}.contract is invalid: {error}")
    if not isinstance(contract, dict):
        fail(f"{name}.contract must contain an object")
    contract["_raw_sha256"] = sha256_bytes(raw)
    return contract


def load_artifact_bytes(root: Path, value: object, name: str) -> bytes:
    if not isinstance(value, str) or not value:
        fail(f"{name} artifact path is required")
    path = Path(value)
    if path.is_absolute() or ntpath.isabs(value) or ".." in path.parts or path.as_posix() != value:
        fail(f"{name} artifact path must be relative without traversal")
    try:
        resolved = (root / path).resolve(strict=True)
    except (OSError, RuntimeError) as error:
        fail(f"{name} artifact cannot be read: {error}")
    if not resolved.is_relative_to(root.resolve()):
        fail(f"{name} artifact path escapes the repository")
    if not resolved.is_file():
        fail(f"{name} artifact must be a regular file")
    current = root
    for part in path.parts:
        current /= part
        if current.is_symlink():
            fail(f"{name} artifact path must not use symbolic links")
    try:
        raw = resolved.read_bytes()
    except OSError as error:
        fail(f"{name} artifact cannot be read: {error}")
    return raw


def load_artifact(root: Path, value: object, name: str) -> tuple[bytes, dict[str, Any]]:
    raw = load_artifact_bytes(root, value, name)
    try:
        artifact = json.loads(raw)
    except ValueError as error:
        fail(f"{name} artifact is not valid JSON: {error}")
    if not isinstance(artifact, dict):
        fail(f"{name} artifact must contain an object")
    return raw, artifact


def verify_render_artifact(root: Path, manifest: dict[str, Any], name: str) -> None:
    render = manifest.get("render")
    if not isinstance(render, dict) or set(render) != {"path", "sha256", "pixel_ratio"}:
        fail(f"{name}.render must bind a real PNG output")
    raw = load_artifact_bytes(root, render["path"], f"{name}.render")
    if not raw.startswith(b"\x89PNG\r\n\x1a\n") or len(raw) < 33 or raw[12:16] != b"IHDR":
        fail(f"{name}.render must be a PNG, not a metrics JSON")
    viewport = require_viewport(manifest.get("viewport"), f"{name}.viewport")
    ratio = require_positive_finite_number(render["pixel_ratio"], f"{name}.render.pixel_ratio")
    dimensions = (math.ceil(viewport["width"] * ratio), math.ceil(viewport["height"] * ratio))
    if (int.from_bytes(raw[16:20], "big"), int.from_bytes(raw[20:24], "big")) != dimensions:
        fail(f"{name}.render dimensions do not match the measured viewport")
    verify_png_decode(raw, dimensions, name)
    digest = require_sha256(render["sha256"], f"{name}.render.sha256")
    if sha256_bytes(raw) != digest:
        fail(f"{name}.render SHA-256 is stale or forged")


def verify_png_decode(raw: bytes, dimensions: tuple[int, int], name: str) -> None:
    if not raw.endswith(b"\x00\x00\x00\x00IEND\xae\x42\x60\x82"):
        fail(f"{name}.render must end with a complete PNG IEND chunk")
    try:
        from PIL import Image
    except ImportError:
        fail("PNG evidence verification requires scripts/release/evidence-requirements.txt")
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("error", Image.DecompressionBombWarning)
            with Image.open(io.BytesIO(raw)) as image:
                if image.format != "PNG" or image.size != dimensions:
                    fail(f"{name}.render is not the expected PNG")
                image.verify()
            with Image.open(io.BytesIO(raw)) as image:
                image.load()
    except (OSError, SyntaxError, ValueError, Image.DecompressionBombWarning, Image.DecompressionBombError) as error:
        fail(f"{name}.render cannot be decoded as a complete PNG: {error}")


def verify_render_run(manifest: dict[str, Any], comparison: dict[str, Any], run: dict[str, Any], target: str, name: str) -> None:
    identity = manifest.get("run_identity")
    expected = {field: run.get(field) for field in ("run_id", "main_sha256", "sidecar_sha256", "fixture_sha256")}
    expected["target"] = target
    if not isinstance(expected["run_id"], str) or not expected["run_id"] or identity != expected:
        fail(f"{name} measured artifact must bind its packaged run identity")
    output = run.get("render_output")
    expected_output = dict(manifest["render"], metrics_path=comparison.get("measured_artifact"), metrics_sha256=comparison.get("measured_sha256"))
    if output != expected_output:
        fail(f"{name} packaged run output does not match the measured artifact")
