from __future__ import annotations

from datetime import date
from pathlib import PurePosixPath
import re
import subprocess
import sys
from document_host_io import decode
from document_host_io import read
from document_host_io import require
from postpublication_controller_scope import git
from postpublication_controller_scope import validate_worktree_clean
from postpublication_source_binding import COMMIT_PATTERN
from postpublication_source_binding import REPOSITORY
from published_git_source import SOURCE_ROOTS
from published_git_source import git_source_identity
from published_git_source import git_workspace_version
from v043_postpublication_scope import EVIDENCE_FILES
from v047_evidence_paths import HOST_FILES
from v047_evidence_paths import CANONICAL_FILES


VERSION = "0.22.45"
TAG = "v" + VERSION
BRANCH = "release/" + TAG + "-public-release-evidence"
EVIDENCE = "evidence/releases/" + TAG + "/"
CHANGES = {"v0-22-45-update-storage-preflight": "update-storage-preflight",
           "v0-22-45-build-identity": "generated-release-identity"}
POLICIES = {
    "0.22.47": {"v0-22-47-katana-contained-fixes": (
        "tab-group-dialog-interaction", "multi-format-document-preview",
        "generated-release-identity", "release-ci-integrity", "canonical-diagram-reference",
        "oss-repository-security", "auto-update", "workspace-shell")},
    "0.22.45": {change: (capability,) for change, capability in CHANGES.items()},
    "0.22.46": {"v0-22-46-startup-png-regex": ("local-asset-preview", "workspace-file-filter")},
}
MANIFESTS = {platform: f"manifests/artifacts-identity-{platform}/identity.json"
             for platform in ("macos", "linux", "windows")}
RECORD_FILES = EVIDENCE_FILES | {"publication-identity.json", "run-admission.json", *MANIFESTS.values()}
TASK = re.compile(r"(?m)^(\s*-\s*\[)[^\]](\]\s+(\d+\.\d+)\b[^\n]*)$")
READINESS_WORKFLOW = ".github/workflows/release-readiness.yml"


def paths(raw):
    return [path.decode("utf-8") for path in raw.split(b"\0") if path]


def validate_route(branch, version, repository):
    require(version in POLICIES and branch == f"release/v{version}-public-release-evidence"
            and repository == REPOSITORY, "exact supported records branch/version/repository required")


def task_inventory(text):
    rows = [(match[3], match[1] + match[2]) for match in TASK.finditer(text)]
    require(rows and len({number for number, _ in rows}) == len(rows), "empty or duplicate task inventory")
    return rows


def archive_change(path, version=VERSION):
    match = re.fullmatch(r"openspec/changes/archive/(\d{4}-\d{2}-\d{2})-([^/]+)/(.+)", path)
    if match is None or match[2] not in POLICIES[version]:
        return None
    date.fromisoformat(match[1])
    return match[2], match[3]


def allowed_path(path, inventory, version=VERSION):
    parsed = PurePosixPath(path)
    if parsed.is_absolute() or ".." in parsed.parts or "\\" in path or str(parsed) != path:
        return False
    evidence = f"evidence/releases/v{version}/"
    if path.startswith(evidence):
        return path[len(evidence):] in RECORD_FILES or (version == "0.22.47" and path in HOST_FILES | CANONICAL_FILES)
    if path in {f"openspec/specs/{capability}/spec.md" for capabilities in POLICIES[version].values()
                for capability in capabilities}:
        return True
    if path in inventory:
        return True
    archived = archive_change(path, version)
    return archived is not None and f"openspec/changes/{archived[0]}/{archived[1]}" in inventory


def verify_scope(root, source, version=VERSION):
    require(version in POLICIES, "unsupported records version")
    changes = POLICIES[version]
    require(COMMIT_PATTERN.fullmatch(source) is not None, "actual published source required")
    require(git_workspace_version(root, source) == "v" + version, "published source version differs")
    git(root, "merge-base", "--is-ancestor", source, "HEAD")
    controller = None
    source_changes = paths(git(root, "diff", "--name-only", "-z", source, "HEAD", "--", *SOURCE_ROOTS))
    if source_changes:
        from document_host_controller import HOST_CONTROLLER_PATHS, verify_binding
        require(version == "0.22.47" and set(source_changes) <= HOST_CONTROLLER_PATHS,
                "published production tree must remain unchanged")
        from v047_evidence_paths import HOST_ACCEPTANCE
        acceptance = decode(read(root / HOST_ACCEPTANCE))
        controller = verify_binding(root, git_source_identity(root, source), acceptance.get("controller"))
    validate_worktree_clean(git(root, "diff", "--name-only", "-z")
                            + git(root, "diff", "--cached", "--name-only", "-z", "HEAD"),
                            git(root, "ls-files", "--others", "--exclude-standard", "-z"))
    inventory = set(paths(git(root, "ls-tree", "-r", "--name-only", "-z", source, "--",
                              *(f"openspec/changes/{change}" for change in changes))))
    changed = paths(git(root, "diff", "--name-only", "--no-renames", "-z", source, "HEAD"))
    from document_host_controller import HOST_CONTROLLER_PATHS
    require(all(allowed_path(path, inventory, version)
                or (controller is not None and path in HOST_CONTROLLER_PATHS) for path in changed),
            f"outside exact v{version[-2:]} records scope")
    tree = git(root, "ls-tree", "-r", "-z", "HEAD", "--", *changed) if changed else b""
    require(all(record.startswith((b"100644 blob ", b"100755 blob "))
                for record in tree.split(b"\0") if record), "nonregular records tree entry")
    locations = {}
    current = set(paths(git(root, "ls-tree", "-r", "--name-only", "-z", "HEAD", "--", "openspec/changes")))
    for change, capabilities in changes.items():
        prefix = f"openspec/changes/{change}/"
        originals = {path for path in inventory if path.startswith(prefix)}
        require(prefix + "tasks.md" in originals, "published task inventory missing")
        roots = {prefix if path.startswith(prefix) else path.rsplit(change + "/", 1)[0] + change + "/"
                 for path in current if path.startswith(prefix) or
                 (archive_change(path, version) is not None and archive_change(path, version)[0] == change)}
        require(len(roots) == 1, "exactly one complete active/archive change required")
        location = roots.pop()
        actual = {path for path in current if path.startswith(location)}
        require(actual == {location + path[len(prefix):] for path in originals}, "change file inventory differs")
        for original in originals:
            target = location + original[len(prefix):]
            before = git(root, "show", f"{source}:{original}")
            after = git(root, "show", f"HEAD:{target}")
            if original == prefix + "tasks.md":
                require(task_inventory(before.decode()) == task_inventory(after.decode()),
                        "task ID/text inventory changed")
                checker = "check-openspec-task-phase.py" if location == prefix else "check-openspec-task-completion.py"
                arguments = [version, change, "post-release-evidence"] if location == prefix else []
                subprocess.run([sys.executable, "-B", str(root / "scripts/release" / checker),
                                *arguments, str(root / target)], check=True, timeout=60)
            else:
                require(before == after, "published change content changed")
        for capability in capabilities:
            spec = f"openspec/specs/{capability}/spec.md"
            if version == "0.22.47":
                delta = git(root, "show", f"{source}:{prefix}specs/{capability}/spec.md").decode()
                require(delta.startswith("## ADDED Requirements\n"), "only published added requirements may sync")
                old = git(root, "show", f"{source}:{spec}").decode()
                require(old.count(delta.removeprefix("## ADDED Requirements\n").strip()) == 1,
                        "published main spec must already contain its delta exactly once")
                require(spec not in changed, "published main spec must remain unchanged")
                continue
            if spec in changed:
                delta = git(root, "show", f"{source}:{prefix}specs/{capability}/spec.md").decode()
                require(delta.startswith("## ADDED Requirements\n"), "only published added requirements may sync")
                synced = git(root, "show", f"HEAD:{spec}").decode()
                parts = synced.split("## Requirements\n")
                previous = git(root, "ls-tree", "--name-only", source, "--", spec)
                old = git(root, "show", f"{source}:{spec}").decode() if previous else None
                expected = (old.rstrip() + "\n\n" if old else "") + delta.removeprefix("## ADDED Requirements\n").strip()
                require(len(parts) == 2 and "## Purpose\n" in parts[0]
                        and (synced.strip() == expected.strip() if old else parts[1].strip() == expected),
                        "spec sync differs from published added requirements")
        locations[change] = location + "tasks.md"
    return changed, locations
