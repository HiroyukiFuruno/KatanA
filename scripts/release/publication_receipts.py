from __future__ import annotations

import subprocess
from archived_publication import asset_url, read_identity, receipt_repository
from document_host_io import decode
from document_host_io import fields
from document_host_io import integer
from document_host_io import moment
from document_host_io import read
from document_host_io import require
from document_host_io import sha
from future_publication_download import api
from future_publication_download import selected_assets
from generated_asset_identity import assets_for
from generated_asset_identity import file_digest
from generated_asset_identity import manifest_metadata
from generated_asset_identity import run_identity
from postpublication_controller_scope import git
from postpublication_source_binding import COMMIT_PATTERN
from postpublication_source_binding import REPOSITORY
from published_git_source import SOURCE_ROOTS
from published_git_source import git_source_identity
from v047_evidence_paths import HOST_FILES
from v047_evidence_paths import CANONICAL_FILES
from v047_evidence_paths import HOST_RECEIPT
from v047_evidence_paths import HOST_MANIFESTS
from publication_paths import MANIFESTS, POLICIES, READINESS_WORKFLOW, VERSION, paths


def verify_receipt(root, receipt, release, source, build_run, build_attempt, manifests, version=VERSION):
    require(version in POLICIES, "unsupported records version")
    tag = "v" + version
    fields(receipt, {"schema", "version", "scope", "document_qa", "github_run_id", "github_run_attempt",
                     "provenance", "release_id", "assets", "controller_commit", "build_manifests"}, "identity receipt")
    require(receipt["schema"] == "katana-published-asset-identity-v1" and receipt["version"] == tag
            and receipt["scope"] == "asset-identity-only" and receipt["document_qa"] == "not_evaluated",
            "actual version-bound identity-only receipt required")
    require(run_identity(receipt["github_run_id"], receipt["github_run_attempt"]) == (build_run, build_attempt),
            "receipt run/attempt differs from admission")
    expected = git_source_identity(root, source)
    require(receipt["provenance"] == expected, "receipt source differs from published Git source")
    controller = receipt["controller_commit"]
    require(isinstance(controller, str) and COMMIT_PATTERN.fullmatch(controller) is not None,
            "actual verification controller commit required")
    require(not git(root, "diff", "--name-only", "-z", source, controller, "--", *SOURCE_ROOTS),
            "receipt controller uses different production input")
    require(integer(receipt["release_id"], "receipt Release id", minimum=1)
            == integer(release["id"], "Release id", minimum=1), "receipt Release id differs")
    selected = selected_assets(release, tag)
    fields(receipt["assets"], set(selected), "receipt assets")
    fields(receipt["build_manifests"], set(MANIFESTS), "receipt build manifests")
    for name, item in selected.items():
        record = fields(receipt["assets"][name], {"asset_id", "size", "sha256", "downloaded_at", "download_url"}, "receipt asset")
        actual_sha = sha(record["sha256"], "receipt asset")
        require(integer(record["asset_id"], "receipt asset id", minimum=1) == integer(item["id"], "asset id", minimum=1)
                and integer(record["size"], "receipt asset size", minimum=1) == integer(item["size"], "asset size", minimum=1)
                and item.get("digest") == "sha256:" + actual_sha
                and record["download_url"] == item.get("browser_download_url")
                == f"https://github.com/{REPOSITORY}/releases/download/{tag}/{name}",
                "receipt asset was replaced or differs from actual API bytes")
        require(moment(record["downloaded_at"], "download time") >= moment(release["published_at"], "publication time"),
                "receipt predates publication")
    for platform, filename in MANIFESTS.items():
        descriptor = fields(receipt["build_manifests"][platform], {"path", "sha256"}, "receipt manifest")
        require(descriptor["path"] == filename and descriptor["sha256"] == file_digest(manifests / filename),
                "receipt manifest path/hash differs")
        record = decode(read(manifests / filename))
        _, identity = manifest_metadata(platform, record, tag)
        require(identity == (build_run, build_attempt) and record["provenance"] == expected,
                "raw manifest source/run/attempt differs")
        for name, descriptor in record["assets"].items():
            downloaded = receipt["assets"][name]
            require((descriptor["sha256"], descriptor["size"]) == (downloaded["sha256"], downloaded["size"]),
                    "raw manifest and actual public asset differ")


def canonical_identity(root, source, directory, api_reader=api):
    result = api_reader(f"repos/{REPOSITORY}/actions/workflows/release-readiness.yml/runs?event=workflow_run&status=success&per_page=100")
    require(isinstance(result, dict) and isinstance(result.get("workflow_runs"), list), "readiness runs unavailable")
    candidates = []
    for run in result["workflow_runs"]:
        require(isinstance(run, dict), "invalid readiness run")
        if (run.get("path") != READINESS_WORKFLOW or run.get("event") != "workflow_run" or run.get("head_branch") != "master"
                or run.get("status") != "completed" or run.get("conclusion") != "success"
                or any(not isinstance(run.get(key), dict) or run[key].get("full_name") != REPOSITORY
                       for key in ("repository", "head_repository"))):
            continue
        head = run.get("head_sha")
        require(isinstance(head, str) and COMMIT_PATTERN.fullmatch(head) is not None, "invalid readiness source")
        if git(root, "diff", "--name-only", "-z", source, head, "--", *SOURCE_ROOTS):
            continue
        run_id, attempt = str(integer(run.get("id"), "readiness run", minimum=1)), str(integer(run.get("run_attempt"), "readiness attempt", minimum=1))
        jobs = api_reader(f"repos/{REPOSITORY}/actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100")
        require(isinstance(jobs, dict) and isinstance(jobs.get("jobs"), list)
                and jobs.get("total_count") == len(jobs["jobs"]), "complete readiness jobs required")
        identity_jobs = [job for job in jobs["jobs"] if job.get("name") == "Verify published asset identity"]
        if len(identity_jobs) != 1 or identity_jobs[0].get("status") != "completed" or identity_jobs[0].get("conclusion") != "success":
            continue
        job = identity_jobs[0]
        require(job.get("run_id") == int(run_id) and job.get("run_attempt") == int(attempt)
                and job.get("head_sha") == head, "readiness job run/attempt/source differs")
        artifacts = api_reader(f"repos/{REPOSITORY}/actions/runs/{run_id}/artifacts?per_page=100")
        require(isinstance(artifacts, dict) and isinstance(artifacts.get("artifacts"), list)
                and artifacts.get("total_count") == len(artifacts["artifacts"]), "complete readiness artifacts required")
        selected = [item for item in artifacts["artifacts"] if item.get("name") == "published-asset-identity"]
        if len(selected) == 1 and selected[0].get("expired") is False:
            artifact_run = selected[0].get("workflow_run")
            require(isinstance(artifact_run, dict) and artifact_run.get("id") == int(run_id)
                    and artifact_run.get("head_sha") == head, "canonical artifact source/run differs")
            candidates.append((integer(run["id"], "readiness run", minimum=1), head))
    require(candidates, "successful canonical public identity artifact missing")
    selected, head = max(candidates)
    subprocess.run(["gh", "run", "download", str(selected), "--repo", REPOSITORY,
                    "--name", "published-asset-identity", "--dir", str(directory)], check=True, timeout=1800)
    receipt = read_identity(directory / "publication-identity.json")
    controller = receipt.get("controller_commit")
    require(isinstance(controller, str) and COMMIT_PATTERN.fullmatch(controller) is not None,
            "canonical controller identity missing")
    require(not git(root, "diff", "--name-only", "-z", head, controller, "--", *SOURCE_ROOTS),
            "receipt differs from trusted readiness production source")
    return receipt


def verify_v47_host_binding(root, release, source, run, attempt, canonical):
    raw = read(root / HOST_RECEIPT)
    host = decode(raw)
    repository = receipt_repository("v0.22.47", raw)
    identity = read_identity(canonical / "publication-identity.json")
    require(host["source_commit"] == source and host["release_id"] == release["id"] == identity["release_id"],
            "host receipt differs from admitted public release")
    payloads = set().union(*assets_for("v0.22.47").values())
    require(set(host["assets"]) == payloads, "host payload asset set differs from published release")
    require(set(identity["assets"]) == payloads | {"checksums.txt"},
            "canonical asset set differs from published release")
    for name, item in host["assets"].items():
        actual = identity["assets"][name]
        expected_url = asset_url(repository, "v0.22.47", name, item["download_url"])
        require(all(item[key] == actual[key] for key in ("asset_id", "size", "sha256"))
                and actual["download_url"] == expected_url,
                "host download differs from admitted public asset")
    for platform, path in HOST_MANIFESTS.items():
        host_manifest = decode(read(root / path))
        admitted = decode(read(canonical / MANIFESTS[platform]))
        require(host_manifest == admitted, "host build manifest differs from admitted publication")
        _, actual_run = manifest_metadata(platform, host_manifest, "v0.22.47")
        require(actual_run == (run, attempt), "host build manifest run or attempt differs")


def verify_v47_record_inventory(root):
    expected = HOST_FILES | CANONICAL_FILES
    tracked = set(paths(git(root, "ls-tree", "-r", "--name-only", "-z", "HEAD", "--", *sorted(expected))))
    require(tracked == expected, "complete v47 host and canonical records required")
