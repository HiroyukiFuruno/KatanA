"""変更した実装だけを対象に、改行なしの最終行を含めて物理行数を数える。"""
from pathlib import Path
from hashlib import sha256
import json
import os
import subprocess
import sys

LIMIT = 200
EXTENSIONS = set("""
.rs .py .rb .sh .bash .zsh .ps1 .js .ts .tsx .jsx .mjs .mts .cjs .astro .css .html
.inc .h .mm .cc .cpp .c .m .hpp .swift .just .tf
""".split())


def git(*args):
    return subprocess.check_output(["git", *args])


def paths(base):
    if base == "--all":
        return git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
    if base == "--worktree":
        return (git("diff", "HEAD", "--name-only", "--no-renames", "-z", "--diff-filter=AMT", "--")
                + git("ls-files", "-z", "--others", "--exclude-standard"))
    if base == "--staged":
        return git("diff", "--cached", "--name-only", "--no-renames", "-z", "--diff-filter=AMT", "--")
    if not base.strip("0"):
        return git("ls-files", "-z")
    return git("diff", base, "HEAD", "--name-only", "--no-renames", "-z", "--diff-filter=AMT", "--")


def approved_library(name, data):
    if not name.startswith("vendor/"):
        return False
    approvals = Path(__file__).parent / "ci/external-library-lines.json"
    pinned = json.loads(approvals.read_text(encoding="utf-8"))["sha256"]
    return pinned.get(name) == sha256(data).hexdigest()


def check(base):
    failures = []
    for name in os.fsdecode(paths(base)).split("\0"):
        path = Path(name)
        if not (path.suffix.lower() in EXTENSIONS or name.startswith(".githooks/")
                or path.name in {"Justfile", "Makefile", "Dockerfile", "openspec"}):
            continue
        if base in {"--worktree", "--all"}:
            if path.is_symlink() or not path.is_file():
                continue
            data = path.read_bytes()
        else:
            revision = "" if base == "--staged" else "HEAD"
            data = git("cat-file", "blob", f"{revision}:{name}")
        count = len(data.splitlines())
        if count > LIMIT and not approved_library(name, data):
            failures.append(f"{name}: {count} > {LIMIT}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(check(sys.argv[1] if len(sys.argv) > 1 else "--worktree"))
