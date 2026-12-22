"""Verify source provenance directly from immutable Git objects."""

from __future__ import annotations

import hashlib
import posixpath
import subprocess
import tomllib
from pathlib import Path
from typing import Any
from published_git_objects import (
    CRATES_IO_SOURCE, EXCLUDED_PARTS, FULL_OID, GIT_TIMEOUT_SECONDS, MAX_BLOB_BYTES,
    MAX_SYMLINK_DEPTH, PublishedGitSourceError, RENDERER_PACKAGES, SHA256, SOURCE_ROOTS,
    _HELPER, _HELPER_SPEC, _commit, _git, _parse_blob_batch, _read_blob_batch,
    _source_entries, _tree_entries, git_environment,
)


def _normalized_link(current: bytes, content: bytes) -> bytes:
    try:
        link = content.decode("utf-8")
        current_text = current.decode("utf-8")
    except UnicodeDecodeError as error:
        raise PublishedGitSourceError("symbolic link path or target is not UTF-8") from error
    if not link or link.startswith("/") or "\\" in link:
        raise PublishedGitSourceError("symbolic link target is absolute or invalid")
    target = posixpath.normpath(posixpath.join(posixpath.dirname(current_text), link))
    if target in {".", ".."} or target.startswith("../") or target.startswith("/"):
        raise PublishedGitSourceError("symbolic link target escapes the repository")
    return target.encode()


def _blob_for(root: Path, oid: bytes, cache: dict[bytes, bytes]) -> bytes:
    if oid not in cache:
        cache.update(_read_blob_batch(root, {oid}))
    return cache[oid]


def _resolve_source(root: Path, tree: dict[bytes, tuple[bytes, bytes, bytes]], path: bytes, cache: dict[bytes, bytes]) -> bytes:
    current = path
    seen = set()
    for _ in range(MAX_SYMLINK_DEPTH):
        if current in seen:
            raise PublishedGitSourceError(f"symbolic link cycle at {path.decode(errors='replace')}")
        seen.add(current)
        entry = tree.get(current)
        if entry is None:
            raise PublishedGitSourceError(f"symbolic link target is missing: {path.decode(errors='replace')}")
        mode, kind, oid = entry
        if kind != b"blob":
            raise PublishedGitSourceError("symbolic link target is not a blob")
        content = _blob_for(root, oid, cache)
        if mode in {b"100644", b"100755"}:
            return content
        if mode != b"120000":
            raise PublishedGitSourceError("symbolic link target is not a regular blob")
        current = _normalized_link(current, content)
    raise PublishedGitSourceError("symbolic link resolution exceeds maximum depth")


def _read_source_blobs(root: Path, tree: dict[bytes, tuple[bytes, bytes, bytes]], paths: list[bytes]) -> dict[bytes, bytes]:
    cache = _read_blob_batch(root, {tree[path][2] for path in paths})
    return {path: _resolve_source(root, tree, path, cache) for path in paths}


def _source_digest(paths: list[bytes], blobs: dict[bytes, bytes]) -> str:
    digest = hashlib.sha256()
    # 既存producerと同じく、リンク元パスにリンク先の内容を結び付ける。
    for path in paths:
        data = blobs[path]
        digest.update(len(path).to_bytes(8, "big"))
        digest.update(path)
        digest.update(len(data).to_bytes(8, "big"))
        digest.update(data)
    return digest.hexdigest()


def _lock_packages(lock_bytes: bytes) -> dict[str, dict[str, Any]]:
    try:
        lock = tomllib.loads(lock_bytes.decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise PublishedGitSourceError("committed Cargo.lock is invalid") from error
    records = [package for package in lock.get("package", []) if isinstance(package, dict) and package.get("name") in RENDERER_PACKAGES]
    if len(records) != len(RENDERER_PACKAGES):
        raise PublishedGitSourceError("Cargo.lock must resolve exactly one KDV, KRR, and KUC package")
    packages = {str(record["name"]): record for record in records}
    if set(packages) != RENDERER_PACKAGES:
        raise PublishedGitSourceError("Cargo.lock must contain exactly KDV, KRR, and KUC packages")
    normalized = {}
    for name, package in packages.items():
        checksum = package.get("checksum")
        version = package.get("version")
        if package.get("source") != CRATES_IO_SOURCE or not isinstance(version, str):
            raise PublishedGitSourceError(f"Cargo.lock {name} must resolve from canonical crates.io")
        if not isinstance(checksum, str) or SHA256.fullmatch(checksum) is None:
            raise PublishedGitSourceError(f"Cargo.lock {name} must declare a canonical checksum")
        normalized[name] = {"version": version, "source": CRATES_IO_SOURCE, "checksum": checksum}
    return normalized


def git_source_identity(root: Path, commit: str) -> dict[str, Any]:
    """Return commit-bound source and dependency identity from Git objects."""
    root = Path(root).resolve()
    commit = _commit(root, commit)
    tree = _tree_entries(root, commit)
    paths = _source_entries(tree)
    blobs = _read_source_blobs(root, tree, paths)
    lock = blobs.get(b"Cargo.lock")
    if lock is None:
        raise PublishedGitSourceError("Cargo.lock is missing from the committed source tree")
    return {
        "source_commit": commit,
        "source_tree_sha256": _source_digest(paths, blobs),
        "cargo_lock_sha256": hashlib.sha256(lock).hexdigest(),
        "published_dependencies": _lock_packages(lock),
    }


def git_workspace_version(root: Path, commit: str) -> str:
    """Read the release version from the same immutable source commit."""
    from postpublication_source_binding import validate_version
    commit = _commit(root, commit)
    tree = _tree_entries(root, commit)
    content = _resolve_source(root, tree, b"Cargo.toml", {})
    document = tomllib.loads(content.decode("utf-8"))
    version = document.get("workspace", {}).get("package", {}).get("version")
    require_version = "v" + version if isinstance(version, str) else ""
    return validate_version(require_version)


def verify_git_provenance(root: Path, value: object, expected_commit: str) -> dict[str, Any]:
    """Require all provenance fields to match the exact expected Git commit."""
    if not isinstance(value, dict):
        raise PublishedGitSourceError("provenance must be an object")
    actual = git_source_identity(root, expected_commit)
    if set(value) != set(actual):
        raise PublishedGitSourceError("provenance fields are incomplete or unexpected")
    if value != actual:
        differing = sorted(key for key in actual if value.get(key) != actual[key])
        raise PublishedGitSourceError(f"provenance does not match committed Git objects: {', '.join(differing)}")
    return actual
