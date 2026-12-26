"""公開済みの版と OpenSpec の保管だけを行う PR の差分を照合する。"""

from datetime import date
import os
from pathlib import Path
import re
import runpy
import subprocess

from postpublication_source_binding import REPOSITORY

VERSION = "0.22.51"
CHANGE = "v0-22-51-dependency-refresh"
BRANCH = f"release/v{VERSION}-public-release-evidence"
CHANGES = Path("openspec/changes")
SPEC = Path("openspec/specs/desktop-release-integrity/spec.md")


def git(*args: str) -> bytes:
    return subprocess.check_output(["git", *args], timeout=30)


def verify_scope(source: str, change=CHANGE, *, revision="HEAD") -> Path:
    specs = {SPEC}
    if change == "v0-22-52-release-backlog":
        specs.add(Path("openspec/specs/release-verification/spec.md"))
    elif change != CHANGE:
        raise ValueError("unregistered release archive")
    active = CHANGES / change
    archive = CHANGES / "archive"
    candidates = list(archive.glob(f"*-{change}"))
    if active.exists() or active.is_symlink() or len(candidates) != 1:
        raise ValueError("expected exactly one archived change and no active copy")
    archived = candidates[0]
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}-" + change, archived.name):
        raise ValueError("invalid archive directory name")
    date.fromisoformat(archived.name[:10])
    paths = [Path(os.fsdecode(p)) for p in git(
        "ls-tree", "-rz", "--name-only", source, "--", str(active)
    ).split(b"\0") if p]
    originals = {path.relative_to(active) for path in paths}
    if Path("tasks.md") not in originals:
        raise ValueError("release tag lacks the original tasks")
    expected = set(paths) | {archived / path for path in originals} | specs
    actual = {Path(os.fsdecode(p)) for p in git(
        "diff", "--name-only", "-z", "--no-renames", source, revision
    ).split(b"\0") if p}
    if actual != expected:
        raise ValueError("only the full archive and spec synchronization are permitted")
    for path in [*specs, *(archived / p for p in originals)]:
        if path.resolve() != path.absolute() or not path.is_file():
            raise ValueError(f"invalid record path: {path}")
        if git("show", f"HEAD:{path}") != path.read_bytes():
            raise ValueError(f"uncommitted record: {path}")
    for path in originals - {Path("tasks.md")}:
        if git("show", f"{source}:{active / path}") != (archived / path).read_bytes():
            raise ValueError(f"archived source changed: {path}")
    return archived / "tasks.md"


def archived_maintenance(version: str) -> bool:
    if (version != "0.22.52" or os.environ.get("KATANA_ARCHIVED_MAINTENANCE") != "true"
            or os.environ.get("GITHUB_ACTIONS") != "true"
            or os.environ.get("GITHUB_EVENT_NAME") != "pull_request"):
        return False
    # 呼び出し元のモード指定だけで保管記録を採用せず、同じイベントと作業ツリーを照合する。
    scope = runpy.run_path(str(Path(__file__).with_name("check-maintenance-scope.py")))
    scope["validate"]()
    return True


def published_tasks(version=VERSION, change=CHANGE) -> Path:
    if (version, change) not in {(VERSION, CHANGE), ("0.22.52", "v0-22-52-release-backlog")}:
        raise ValueError("unexpected archive and version")
    branch = os.environ.get("GITHUB_HEAD_REF") or git("branch", "--show-current").decode().strip()
    ci_followup = (version == "0.22.52" and re.fullmatch(r"release/ci-[a-z0-9][a-z0-9-]*", branch)
                   and os.environ.get("GITHUB_ACTIONS") == "true"
                   and os.environ.get("GITHUB_EVENT_NAME") == "pull_request"
                   and os.environ.get("RELEASE_CONTROL_ONLY") == "true")
    verify_merged_archive = ci_followup or archived_maintenance(version)
    if not verify_merged_archive and branch != f"release/v{version}-public-release-evidence":
        raise ValueError("wrong release evidence branch")
    tag = f"v{version}"
    source = subprocess.check_output(
        ["gh", "api", f"repos/{REPOSITORY}/commits/{tag}", "--jq", ".sha"],
        text=True, timeout=60,
    ).strip()
    if not re.fullmatch("[a-f0-9]{40}", source):
        raise ValueError("invalid published source")
    if git("rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}").decode().strip() != source:
        raise ValueError("published tag differs from local tag")
    git("merge-base", "--is-ancestor", source, "HEAD")
    if verify_merged_archive:
        from archive_product_scope import verify_records
        return verify_records(source, archived_base=os.environ["RELEASE_BASE_SHA"])
    return verify_scope(source, change)
