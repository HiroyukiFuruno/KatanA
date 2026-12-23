from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def run_sampler(sample, validate_pid, description) -> int:
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("pid", type=int)
    parser.add_argument("output", type=Path, nargs="?")
    parser.add_argument("--expected-start-identity")
    parser.add_argument("--expected-executable")
    args = parser.parse_args()
    expected = {
        key: value
        for key, value in (
            ("start_identity", args.expected_start_identity),
            ("executable", args.expected_executable),
        )
        if value is not None
    }
    try:
        validate_pid(args.pid)
        result = sample(args.pid, expected or None)
    except ValueError as error:
        parser.error(str(error))
    encoded = json.dumps(result, sort_keys=True) + "\n"
    if args.output is not None:
        try:
            args.output.write_text(encoded, encoding="utf-8")
        except OSError as error:
            print(f"FAIL: sampler output write failed: {error}", file=sys.stderr)
            return 2
    print(encoded, end="")
    return 0 if result["status"] == "ok" else 2
