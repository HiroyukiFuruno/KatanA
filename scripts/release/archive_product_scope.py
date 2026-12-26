"""公開記録のみを移したとき、タグ・検査履歴・配布物と全変更内容を照合する。"""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import re
import runpy
import subprocess

from archive_51 import git, verify_scope, SPEC
from ci_run_admission import job_history_command
from ci_run_receipt import make_receipt
from document_host_io import decode, read, require
from future_publication_download import api, selected_assets
from generated_asset_identity import file_digest, manifest_metadata
from publication_receipts import canonical_identity
from postpublication_source_binding import REPOSITORY
from published_git_source import verify_git_provenance

TAG = "v0.22.52"
CHANGE = "v0-22-52-release-backlog"
NEW_SPEC = Path("openspec/specs/release-verification/spec.md")
TITLE = "# release-verification Specification\n\n## Purpose\n\n公開元と配布物の対応、任意の配布先への登録を検証する。\n\n## Requirements\n\n"


def verified_specs(original, modified, added):
    section = "### Requirement: 公開依存と品質基準"
    start = original.index(section)
    end = original.index("\n### Requirement: ", start)
    require(modified.startswith("## MODIFIED Requirements\n\n" + section), "unexpected modified spec")
    require(added.startswith("## ADDED Requirements\n\n### Requirement: "), "unexpected new spec")
    replace = modified.split("\n\n", 1)[1].strip()
    return original[:start] + replace + "\n" + original[end:], TITLE + added.split("\n\n", 1)[1].strip() + "\n"


def merged_pulls(revision):
    return api(f"repos/yukiyukiyukihiro/KatanA/commits/{revision}/pulls")


def merged_maintenance(before, after):
    parents = git("rev-list", "--parents", "-1", after).decode().split()[1:]
    if len(parents) != 2 or parents[0] != before:
        return False
    # PRの名前だけで過去の変更を許可せず、マージした親と当時の差分を突き合わせる。
    scope = runpy.run_path(str(Path(__file__).with_name("check-maintenance-scope.py")))
    for pr in merged_pulls(after):
        if not pr.get("merged_at") or pr.get("merge_commit_sha") != after:
            continue
        base, head = pr["base"], pr["head"]
        repo = base["repo"]
        if (base["ref"] != "master" or head["sha"] != parents[1]
                or repo["id"] != 1181564363 or repo["owner"]["id"] != 58550284
                or (head.get("repo") or {}).get("id") != repo["id"]
                or re.fullmatch(scope["BRANCH"], head["ref"]) is None):
            continue
        scope["validate_changes"](before, after, repo, head)
        return True
    return False


def archive_revision(source, base):
    require(re.fullmatch(r"[0-9a-f]{40}", base), "invalid archive revision")
    git("merge-base", "--is-ancestor", base, "HEAD")
    # WHY: タグ直後の保管マージを一度だけ検証し、以後の各マージは当時の公開対象判定で照合する。
    history = git("rev-list", "--reverse", "--first-parent", f"{source}..{base}").decode().split()
    require(history and git("rev-parse", history[0] + "^1").decode().strip() == source,
            "release is not the parent of the archive")
    archive = history[0]
    require(not git("diff", "--name-only", archive, "HEAD", "--", "openspec"),
            "the merged archive cannot change during CI updates")
    classify = runpy.run_path(str(Path(__file__).with_name("classify-release-change.py")))
    for before, after in zip(history, history[1:]):
        require(not git("diff", "--name-only", before, after, "--", "openspec")
                and (classify["release_control_delta"](Path.cwd(), before, after)
                     or merged_maintenance(before, after)),
                "non-CI changes intervened after archival")
    return archive


def verify_records(source, *, archived_base=None):
    revision = "HEAD" if archived_base is None else archive_revision(source, archived_base)
    tasks = verify_scope(source, CHANGE, revision=revision)
    old = git("show", f"{source}:openspec/changes/{CHANGE}/tasks.md")
    require(old.replace(b"- [ ] 4.", b"- [x] 4.") == tasks.read_bytes()
            and b"[ ]" not in tasks.read_bytes(), "unexpected task changes")
    records = tasks.parent
    specs = verified_specs(git("show", f"{source}:{SPEC}").decode(),
                           (records / SPEC.relative_to("openspec")).read_text(),
                           (records / NEW_SPEC.relative_to("openspec")).read_text())
    require(specs == (SPEC.read_text(), NEW_SPEC.read_text()), "formal requirements differ")
    for path in [SPEC, NEW_SPEC, *[p for p in tasks.parent.rglob("*") if p.is_file()]]:
        require(git("ls-tree", "HEAD", "--", str(path)).startswith(b"100644 blob "), "invalid file mode")
    return tasks


def source_ci(source):
    command = ["gh", "run", "list", "--workflow", "test-and-build.yml", "--commit", source,
               "--json", "headSha,event,databaseId,createdAt", "--limit", "50"]
    rows = decode(subprocess.check_output(command, timeout=60))
    latest = max((r for r in rows if r["event"] in {"push", "workflow_dispatch"} and r["headSha"] == source),
                 key=lambda r: (r["createdAt"], r["databaseId"]))
    run_id = latest["databaseId"]
    url = f"repos/{REPOSITORY}/actions/runs/{run_id}"
    before = api(url)
    jobs = decode(subprocess.check_output(job_history_command(url), timeout=60))
    tree = git("rev-parse", f"{source}^{{tree}}").decode().strip()
    return make_receipt(before, jobs, api(url), source, run_id, REPOSITORY, tree)


def validate_assets(receipt, release):
    require(receipt["version"] == TAG and receipt["release_id"] == release["id"], "release mismatch")
    assets = selected_assets(release, TAG)
    require(assets.keys() == receipt["assets"].keys(), "published asset set differs")
    for name, item in assets.items():
        record = receipt["assets"][name]
        require(item["id"] == record["asset_id"] and item["size"] == record["size"]
                and item["digest"] == "sha256:" + record["sha256"], "published asset changed")


def published_source(source, directory):
    root = Path.cwd()
    receipt = canonical_identity(root, source, directory)
    require(receipt["controller_commit"] == source, "different publication controller")
    verify_git_provenance(root, receipt["provenance"], source)
    validate_assets(receipt, api(f"repos/{REPOSITORY}/releases/tags/{TAG}"))
    for platform in ("windows", "macos", "linux"):
        path = directory / f"manifests/artifacts-identity-{platform}/identity.json"
        require(file_digest(path) == receipt["build_manifests"][platform]["sha256"], "manifest changed")
        manifest = decode(read(path))
        manifest_metadata(platform, manifest, TAG)
        require(manifest["provenance"] == receipt["provenance"]
                and manifest["github_run_id"] == receipt["github_run_id"], "different build")
    return receipt["provenance"]["source_tree_sha256"]


def main():
    source = api(f"repos/{REPOSITORY}/commits/{TAG}")["sha"]
    require(source == os.environ["BASE_SHA"] == git("rev-parse", f"refs/tags/{TAG}^{{commit}}").decode().strip(),
            "archive is not based on the current release tag")
    require(not git("status", "--porcelain", "--untracked-files=all"), "dirty archive checkout")
    verify_records(source)
    with TemporaryDirectory() as directory:
        digest = published_source(source, Path(directory))
    ci = source_ci(source)
    require(api(f"repos/{REPOSITORY}/commits/{TAG}")["sha"] == source, "tag moved")
    print(f"OpenSpec archive only. Source {source} digest {digest} CI {ci['run_id']}/{ci['run_attempt']}")
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        print("verified=true", file=output)


if __name__ == "__main__":
    main()
