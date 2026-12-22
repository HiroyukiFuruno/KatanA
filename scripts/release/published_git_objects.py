from __future__ import annotations

import importlib.util
import re
import subprocess
from pathlib import Path


_HELPER_SPEC = importlib.util.spec_from_file_location(
    "_document_fidelity_acceptance_evidence",
    Path(__file__).with_name("check-document-fidelity-acceptance-evidence.py"),
)
if _HELPER_SPEC is None or _HELPER_SPEC.loader is None:
    raise ImportError("cannot load acceptance evidence helper")
_HELPER = importlib.util.module_from_spec(_HELPER_SPEC)
_HELPER_SPEC.loader.exec_module(_HELPER)
CRATES_IO_SOURCE = _HELPER.CRATES_IO_SOURCE
EXCLUDED_PARTS = _HELPER.EXCLUDED_PARTS
RENDERER_PACKAGES = _HELPER.RENDERER_PACKAGES
SOURCE_ROOTS = _HELPER.SOURCE_ROOTS
git_environment = _HELPER.git_environment

FULL_OID = re.compile(r"[0-9a-f]{40}\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
MAX_SYMLINK_DEPTH = 40
GIT_TIMEOUT_SECONDS = 60
MAX_BLOB_BYTES = 512 * 1024 * 1024


class PublishedGitSourceError(ValueError):
    """Raised when Git objects do not prove the requested published identity."""


def _git(root: Path, *args: str, input: bytes | None = None) -> bytes:
    try:
        result = subprocess.run(
            ["git", "-C", str(root), *args],
            input=input,
            check=False,
            capture_output=True,
            env=git_environment(),
            timeout=GIT_TIMEOUT_SECONDS,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        raise PublishedGitSourceError(f"cannot read Git objects: {error}") from error
    if result.returncode:
        detail = result.stderr.decode(errors="replace").strip()
        raise PublishedGitSourceError(f"cannot read Git objects: {detail or 'git failed'}")
    return result.stdout


def _commit(root: Path, commit: str) -> str:
    if not isinstance(commit, str) or FULL_OID.fullmatch(commit) is None:
        raise PublishedGitSourceError("commit must be a full lowercase 40-character object ID")
    if _git(root, "cat-file", "-t", commit) != b"commit\n":
        raise PublishedGitSourceError("source object must be a commit")
    resolved = _git(root, "rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
    if resolved != commit:
        raise PublishedGitSourceError("commit object ID does not match the supplied full ID")
    return commit


def _tree_entries(root: Path, commit: str) -> dict[bytes, tuple[bytes, bytes, bytes]]:
    raw = _git(root, "ls-tree", "-r", "-z", "--full-tree", commit)
    entries = {}
    for record in raw.split(b"\0"):
        if not record:
            continue
        try:
            metadata, path = record.split(b"\t", 1)
            mode, kind, oid = metadata.split(b" ")
        except ValueError as error:
            raise PublishedGitSourceError("Git tree contains an invalid entry") from error
        entries[path] = (mode, kind, oid)
    return entries


def _source_entries(tree: dict[bytes, tuple[bytes, bytes, bytes]]) -> list[bytes]:
    selected = []
    for path, (mode, kind, _oid) in tree.items():
        try:
            relative = path.decode("utf-8")
        except UnicodeDecodeError as error:
            raise PublishedGitSourceError("source tree path is not UTF-8") from error
        if not any(relative == root or relative.startswith(root + "/") for root in SOURCE_ROOTS):
            continue
        if any(part in EXCLUDED_PARTS for part in Path(relative).parts):
            continue
        if kind != b"blob" or mode not in {b"100644", b"100755", b"120000"}:
            raise PublishedGitSourceError(f"source entry is not a file or symbolic link: {relative}")
        selected.append(path)
    return sorted(selected)


def _parse_blob_batch(raw: bytes, object_ids: list[bytes]) -> dict[bytes, bytes]:
    cursor = 0
    blobs = {}
    for oid in object_ids:
        header_end = raw.find(b"\n", cursor)
        if header_end < 0:
            raise PublishedGitSourceError("truncated Git object header")
        header = raw[cursor:header_end].split()
        cursor = header_end + 1
        if len(header) != 3 or header[0] != oid or header[1] != b"blob":
            raise PublishedGitSourceError("tree entry does not resolve to a blob")
        if not header[2].isdigit():
            raise PublishedGitSourceError("Git blob size is invalid")
        size = int(header[2])
        if size > MAX_BLOB_BYTES:
            raise PublishedGitSourceError("Git blob exceeds the size limit")
        end = cursor + size
        if end >= len(raw) or raw[end:end + 1] != b"\n":
            raise PublishedGitSourceError("truncated Git blob data")
        blobs[oid] = raw[cursor:end]
        cursor = end + 1
    if cursor != len(raw):
        raise PublishedGitSourceError("unexpected trailing Git object data")
    return blobs


def _read_blob_batch(root: Path, object_ids: set[bytes]) -> dict[bytes, bytes]:
    if not object_ids:
        return {}
    ordered = sorted(object_ids)
    request = b"".join(oid + b"\n" for oid in ordered)
    return _parse_blob_batch(_git(root, "cat-file", "--batch", input=request), ordered)
