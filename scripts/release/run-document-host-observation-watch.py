#!/usr/bin/env python3
"""Coordinate the existing document-host recorder around native app actions."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import sys
from observation_close import close_stage, sample_journal_complete, stable_close_sample
from observation_open import ensure_ready_budget, identity, open_stage, ready_candidate, snapshot
from observation_status import (
    RECORDER_PATH, RELEASE, ROOT, ReceiptWatch, Status, TMP, WatchError, ensure_run_outputs,
    load_recorder, now, output_names, safe_new,
)


def parser():
    root = argparse.ArgumentParser(description=__doc__)
    stages = root.add_subparsers(dest="stage", required=True)
    for name in ("open", "close"):
        p = stages.add_parser(name)
        p.add_argument("--run-directory", type=Path, required=True)
        p.add_argument("--prefix", required=True)
        p.add_argument("--cycle", type=int, required=True)
        p.add_argument("--kind", choices=("office", "html"), required=True)
        p.add_argument("--status-file", type=Path, required=True)
        p.add_argument("--log-file", type=Path, required=True)
        if name == "open":
            p.add_argument("--input", type=Path, required=True)
        else:
            p.add_argument("--sample-timeout-seconds", type=float, required=True,
                           help="separate operational deadline after the recorded closed time")
    return root


def main() -> int:
    args = parser().parse_args()
    status = None
    try:
        if RECORDER_PATH.is_symlink() or not RECORDER_PATH.is_file():
            raise WatchError("existing recorder missing or unsafe")
        recorder = load_recorder()
        recorder.validate_run(args.run_directory)
        label = recorder.validate_label(args.prefix, args.cycle, args.kind)
        ensure_run_outputs(args.run_directory, label, args.stage)
        if args.stage == "open":
            if not args.input.is_absolute() or args.input.is_symlink() or not args.input.is_file():
                raise WatchError("input must be an actual absolute original file")
        elif not 0 < args.sample_timeout_seconds <= 7200:
            raise WatchError("separate sample timeout must be in (0, 7200] seconds")
        status = Status(args.status_file, args.log_file, args.stage, args.run_directory, label)
        if args.stage == "open":
            open_stage(args, recorder, status, label)
        else:
            close_stage(args, recorder, status, label)
        return 0
    except KeyboardInterrupt:
        error = "watcher interrupted"
        if status is not None:
            status.write("failed", False, error=error)
        print("ERROR: " + error, file=sys.stderr)
        return 130
    except (ValueError, RuntimeError, OSError, KeyError, TypeError, IndexError) as error:
        if status is not None:
            try:
                status.write("failed", False, error=str(error))
            except Exception:
                pass
        print("ERROR: private native watcher: " + str(error), file=sys.stderr)
        return 1
    finally:
        if status is not None:
            status.close()


if __name__ == "__main__":
    raise SystemExit(main())
