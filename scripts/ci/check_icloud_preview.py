"""Validate a real iCloud transition without evicting or editing the originals."""

import os
from pathlib import Path
import stat
import subprocess
import sys


def preview_input(name: str, extensions: set[str]) -> Path:
    path = Path(os.environ.get(name, ""))
    if not path.is_absolute() or path.suffix.lower() not in extensions:
        raise SystemExit(f"Set {name} to an absolute path ending in {sorted(extensions)}")
    info = path.stat()
    if not stat.S_ISREG(info.st_mode) or info.st_size == 0:
        raise SystemExit(f"{name} must identify a nonempty regular file")
    return path


def verify_state(files: list[Path], expected: bool) -> None:
    for path in files:
        info = path.stat()
        missing = bool(info.st_flags & stat.SF_DATALESS)
        print(f"{path.suffix} size={info.st_size} dataless={missing}", flush=True)
        if missing != expected:
            raise SystemExit(f"{path.suffix}: expected dataless={expected}")


def main() -> None:
    if sys.platform != "darwin" or not hasattr(stat, "SF_DATALESS"):
        raise SystemExit("This test needs macOS and Python with stat.SF_DATALESS")
    files = [
        preview_input("KATANA_TEST_PREVIEW_PNG", {".png"}),
        preview_input("KATANA_TEST_PREVIEW_OFFICE", {".docx", ".xlsx", ".pptx"}),
    ]
    verify_state(files, True)
    subprocess.run(
        ["cargo", "test", "--locked", "-p", "katana-ui", "--lib", "preview_file_opens_",
         "--", "--nocapture", "--test-threads=1"],
        check=True,
    )
    verify_state(files, False)


if __name__ == "__main__":
    main()
