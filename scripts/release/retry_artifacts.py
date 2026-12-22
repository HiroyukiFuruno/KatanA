"""部分再実行時だけ、採用元のアーカイブと実際に配布する全バイトを照合する。"""
from hashlib import file_digest
import json
from pathlib import Path
import subprocess
import tempfile
import zipfile

from document_host_io import decode, read, require
from generated_asset_identity import assets_for, manifest_metadata, run_identity
from postpublication_source_binding import REPOSITORY, WORKFLOW
from retry_producers import github_producers


def verify_archive(stream, descriptor, files):
    stream.seek(0)
    actual = file_digest(stream, "sha256").hexdigest()
    require(descriptor["digest"] == "sha256:" + actual, "artifact archive digest differs")
    with zipfile.ZipFile(stream) as archive:
        require(sorted(archive.namelist()) == sorted(files), "artifact member set differs")
        for name, path in files.items():
            require(archive.getinfo(name).file_size == path.stat().st_size, "archived payload size differs")
            with archive.open(name) as entry, path.open("rb") as local:
                require(file_digest(entry, "sha256").digest() == file_digest(local, "sha256").digest(),
                        "admitted artifact bytes differ")


def verify_download(descriptor, files):
    endpoint = f"repos/{REPOSITORY}/actions/artifacts/{descriptor['id']}/zip"
    with tempfile.TemporaryFile() as stream:
        subprocess.run(["gh", "api", endpoint], stdout=stream, check=True, timeout=900)
        verify_archive(stream, descriptor, files)


def verify_attestation(path, run_id, attempt):
    result = subprocess.run([
        "gh", "attestation", "verify", str(path), "--repo", REPOSITORY,
        "--signer-workflow", f"{REPOSITORY}/{WORKFLOW}", "--format", "json"
    ], capture_output=True, check=True, text=True, timeout=180)
    invocation = f"https://github.com/{REPOSITORY}/actions/runs/{run_id}/attempts/{attempt}"
    require(any(item["verificationResult"]["statement"]["predicate"]["runDetails"]["metadata"]["invocationId"]
                == invocation for item in json.loads(result.stdout)), "attestation not from publishing attempt")


def retry_evidence(assets: Path, manifests: Path, version, run_id, attempt, *, published=False):
    run_identity(run_id, attempt)
    layout = assets_for(version)
    manifest_paths = {p: manifests / f"artifacts-identity-{p}/identity.json" for p in layout}
    attempts = {}
    for platform, path in manifest_paths.items():
        record = decode(read(path))
        _, (producer_run, producer_attempt) = manifest_metadata(platform, record, version)
        require(producer_run == run_id, "manifest from different workflow run")
        attempts[platform] = int(producer_attempt)
    if set(attempts.values()) == {int(attempt)}:
        return {}
    require(tuple(map(int, version[1:].split("."))) >= (0, 22, 52), "historical release requires one attempt")
    producers = github_producers(run_id, attempt, attempts)
    for platform, descriptor in producers.items():
        verify_download(descriptor["manifest"], {f"identity-{platform}.json": manifest_paths[platform]})
        verify_download(descriptor["package"], {name: assets / name for name in layout[platform]})
    if published:
        for path in assets.iterdir():
            verify_attestation(path, run_id, attempt)
    print(f"run={run_id} publishing_attempt={attempt} verified_builds={json.dumps(producers, sort_keys=True)}")
    return producers
