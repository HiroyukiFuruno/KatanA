#!/usr/bin/env python3
"""Prepare a byte-bound Windows startup comparison payload.

This helper only validates the build-job identity and extracts the existing
startup-smoke PowerShell body.  It does not unpack or execute the product.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
from pathlib import Path
from startup_payload import (
    ARCHIVE_NAME, MAIN_ENTRY, ORIGINAL_BLOCK_SHA256, PLATFORM, PreparationError, SMOKE_NAME,
    VERSION, WORKER_ENTRY, _git_head, _hex_sha, _positive_decimal, _read_json, _require,
    _sha256, _sha256_bytes, _zip_entry_sha256, validate_payload,
)


def extract_original_smoke_block(workflow: Path) -> tuple[str, str]:
    """Extract the one existing smoke step and de-indent its PowerShell body."""
    source = workflow.read_text(encoding="utf-8")
    starts = [match.start() for match in re.finditer(
        r"(?m)^      - name: Smoke launch packaged Windows app\n", source)]
    _require(len(starts) == 1, "trusted workflow must contain exactly one Windows smoke step")
    start = starts[0]
    next_step = re.search(r"(?m)^      - name: ", source[start + 1:])
    _require(next_step is not None, "Windows smoke step has no following step boundary")
    end = start + 1 + next_step.start()
    block = source[start:end]
    _require(_sha256_bytes(block.encode("utf-8")) == ORIGINAL_BLOCK_SHA256,
             "original Windows smoke block changed")
    expected_header = (
        "      - name: Smoke launch packaged Windows app\n"
        "        id: windows_startup_smoke\n"
        "        shell: pwsh\n"
        "        run: |\n"
    )
    _require(block.startswith(expected_header), "Windows smoke step header changed")
    body = block[len(expected_header):]
    lines = body.splitlines(keepends=True)
    _require(lines and lines[-1].strip() == "", "Windows smoke step separator changed")
    lines = lines[:-1]
    _require(lines and all(not line.strip() or line.startswith("          ") for line in lines),
             "Windows smoke body indentation changed")
    powershell = "".join(line[10:] for line in lines)
    _require(powershell and not powershell.endswith("\n      "), "invalid Windows smoke body")
    return block, powershell


def prepare(args: argparse.Namespace) -> None:
    payload = Path(args.payload_dir).resolve()
    workflow = Path(args.workflow).resolve()
    output_script = Path(args.output_script).resolve()
    output_metadata = Path(args.output_metadata).resolve()
    identity = validate_payload(
        payload,
        expected_version=args.expected_version,
        expected_source_commit=args.expected_source_commit,
        expected_run_id=args.expected_run_id,
        expected_run_attempt=args.expected_run_attempt,
        current_root=Path(args.current_root).resolve(),
    )
    block, powershell = extract_original_smoke_block(workflow)
    output_script.parent.mkdir(parents=True, exist_ok=True)
    output_metadata.parent.mkdir(parents=True, exist_ok=True)
    output_script.write_text(powershell, encoding="utf-8", newline="")
    identity.update({
        "workflow_block_sha256": _sha256_bytes(block.encode("utf-8")),
        "powershell_body_sha256": _sha256_bytes(powershell.encode("utf-8")),
    })
    output_metadata.write_text(json.dumps(identity, indent=2) + "\n", encoding="utf-8", newline="")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--payload-dir", required=True)
    parser.add_argument("--workflow", required=True)
    parser.add_argument("--current-root", required=True)
    parser.add_argument("--output-script", required=True)
    parser.add_argument("--output-metadata", required=True)
    parser.add_argument("--expected-version", required=True)
    parser.add_argument("--expected-source-commit", required=True)
    parser.add_argument("--expected-run-id", required=True)
    parser.add_argument("--expected-run-attempt", required=True)
    args = parser.parse_args()
    try:
        prepare(args)
    except (OSError, PreparationError) as error:
        print(f"ERROR: Windows startup comparison preparation: {error}")
        return 1
    print("OK: Windows comparison payload and original smoke body prepared")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
