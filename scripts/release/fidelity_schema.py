from __future__ import annotations

import hashlib
import re


TARGET = "v0.22.42"
EVIDENCE_RELATIVE = (
    "openspec/changes/post-v0-22-41-document-fidelity-regressions/evidence/"
    "document-acceptance-v0.22.42.json"
)
CRATES_IO_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
RENDERER_PACKAGES = {
    "katana-document-viewer",
    "katana-render-runtime",
    "katana-ui-core",
}
SUPPORTED_TARGETS = {
    "macos-arm64",
    "macos-x86_64",
    "linux-x86_64",
    "windows-x86_64",
}
ORIGINAL_HTML_SHA256 = "c02d2d7a2420e4e15e3d98a044a310c67bc75fa858c95c4867b9c3f5d7aca012"
SHA256 = 64
MAX_NORMAL_CLOSE_MS = 5000
MAX_COLD_RSS_DELTA_BYTES = 196608 * 1024
MAX_WARM_STEADY_DELTA_BYTES = 65536 * 1024
MAX_COLD_PHYSICAL_FOOTPRINT_DELTA_BYTES = 196608 * 1024
MAX_WARM_PHYSICAL_FOOTPRINT_DELTA_BYTES = 65536 * 1024
SHA256_PATTERN = re.compile(r"[0-9a-fA-F]{64}")
SOURCE_ROOTS = (
    "Cargo.toml",
    "Cargo.lock",
    ".cargo",
    "crates",
    "vendor",
    "scripts",
    "platforms",
    ".github",
    "assets",
    "just",
    "Justfile",
    "lefthook.yml",
    "Makefile",
)
EXCLUDED_PARTS = {"evidence", "tasks.md", "docs", "target", "__pycache__", "node_modules"}
SUPPLIED_OFFICE_FIXTURES = {
    "a1b7e22021218d314bc2d90c526d6d682981828b67cef6e61d8cb2a71ef5742a": "docx",
    "04bf541a7cdb4e332e1f58cc8dc14148e2fd46110fb6c73a77bbafbcaa768aaa": "xlsx",
    "c77f80d3f28daf69c19d3c9986e60f2bf1bdc2cba81b55aea3fb2e741ce00756": "xlsx",
    "77b03ab621c3d197db1bd7b1a6a6a5b544fac56ecf12c24eca2f4fd6fd3e15a9": "xlsx",
    "34f462ac1c38e581f8b286f549aaf54fe55cd45c6d28a16cfbf1ebb163b3af57": "pptx",
    "0d034ac494a6c7757516d99ea2dd7f8d47217c47fd050ee84ce469ee708d9cdb": "pptx",
    "ebe4633b927ecf2895d057ac3301d4f6ba2fd8dde6cfdbe9cdab4039dc4e37f4": "pptx",
}


class AcceptanceEvidenceError(RuntimeError):
    """Raised when acceptance evidence is missing or cannot prove release readiness."""


def fail(message: str) -> None:
    raise AcceptanceEvidenceError(message)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def require_sha256(value: object, name: str) -> str:
    if not isinstance(value, str) or SHA256_PATTERN.fullmatch(value) is None:
        fail(f"{name} must be a SHA-256 hex string")
    return value.lower()
