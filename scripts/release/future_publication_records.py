"""許可済み版の公開後記録を実tag・CI証跡・不変の製品sourceへ結合する。"""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from document_host_io import read
from document_host_io import require
from future_publication_download import api
from future_publication_download import selected_assets
from future_publication_download import verify_unchanged
from postpublication_controller_scope import git
from postpublication_run_admission import admit
from postpublication_source_binding import REPOSITORY
from postpublication_source_binding import verify_tag_source
from publication_paths import (
    BRANCH, CHANGES, EVIDENCE, MANIFESTS, POLICIES, READINESS_WORKFLOW, RECORD_FILES, TAG,
    TASK, VERSION, allowed_path, archive_change, paths,
    task_inventory, validate_route, verify_scope,
)
from publication_receipts import (
    canonical_identity, verify_receipt, verify_v47_host_binding,
    verify_v47_record_inventory,
)


def verify(root, branch, version, repository):
    validate_route(branch, version, repository)
    tag_name = "v" + version
    actual_branch = os.environ.get("GITHUB_HEAD_REF") or git(root, "branch", "--show-current").decode().strip()
    require(actual_branch == branch, "checkout is not exact records branch")
    release = api(f"repos/{REPOSITORY}/releases/tags/{tag_name}")
    selected_assets(release, tag_name)
    tag = api(f"repos/{REPOSITORY}/commits/{tag_name}")
    require(isinstance(tag, dict), "actual published tag missing")
    source = tag.get("sha")
    verify_tag_source(tag, source)
    git(root, "fetch", "--no-tags", f"https://github.com/{REPOSITORY}.git",
        f"refs/tags/{tag_name}:refs/tags/{tag_name}", "refs/heads/master")
    require(git(root, "rev-parse", "--verify", tag_name + "^{commit}").decode().strip() == source,
            "local tag differs from actual published tag")
    changed, tasks = verify_scope(root, source, version)
    if version == "0.22.47":
        verify_v47_record_inventory(root)
    with tempfile.TemporaryDirectory(prefix=f"katana-v{version}-records-") as temporary:
        work = Path(temporary)
        run, attempt, admitted = admit(source, tag_name, work / "admission.json")
        require(admitted == source, "admitted source differs")
        canonical = work / "canonical"
        receipt = canonical_identity(root, source, canonical)
        verify_receipt(root, receipt, release, source, str(run), str(attempt), canonical, version)
        if version == "0.22.47":
            from document_host_acceptance import verify as verify_host
            from v047_canonical_reference import verify as verify_canonical
            verify_host(root, phase="postpublication", publication_version=tag_name)
            verify_canonical(root, source, release)
            verify_v47_host_binding(root, release, source, str(run), str(attempt), canonical)
        evidence = root / f"evidence/releases/{tag_name}/"
        for filename in ("publication-identity.json", *MANIFESTS.values()):
            require(read(evidence / filename) == read(canonical / filename), "committed evidence differs from canonical CI artifact")
        verify_unchanged(release, api(f"repos/{REPOSITORY}/releases/tags/{tag_name}"), tag_name)
        verify_tag_source(api(f"repos/{REPOSITORY}/commits/{tag_name}"), source)
    return {"published_source": source, "scoped_paths": changed, "task_files": tasks}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--branch", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--repository", required=True)
    args = parser.parse_args()
    print(verify(args.root.resolve(), args.branch, args.version, args.repository))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as error:
        raise SystemExit(f"publication records refused: {error}") from error
