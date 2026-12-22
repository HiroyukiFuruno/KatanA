"""再実行でコピーされるジョブと、実際に生成されたアーカイブの境界を検証する。"""
from copy import deepcopy
import hashlib
from io import BytesIO
from pathlib import Path
import tempfile
import unittest
import zipfile

from document_host_io import HostEvidenceError
from retry_artifacts import verify_archive
from retry_producers import PLATFORMS, REPOSITORY, WORKFLOW, evidence


def step(name, tick):
    return {"name": name, "status": "completed", "conclusion": "success",
            "started_at": f"2026-12-07T17:00:{tick:02}Z",
            "completed_at": f"2026-12-07T17:00:{tick + 1:02}Z"}


def sample():
    repo = {"id": 91, "full_name": REPOSITORY}
    run = {"repository": repo, "head_repository": repo, "path": WORKFLOW, "event": "pull_request",
           "id": 13, "run_attempt": 2, "head_sha": "a" * 40}
    attempts = {"macos": 1, "windows": 1, "linux": 2}
    jobs, artifacts = [], []
    for platform, label in PLATFORMS.items():
        job = step(f"Build {label}", 1)
        job.update(id=len(jobs) + 1, head_sha=run["head_sha"], run_id=13,
                   run_attempt=attempts[platform], steps=[
                       step(f"Upload generated {label} payload identity", 2),
                       step(f"Smoke launch packaged {label} app", 4),
                       step(f"Upload {label} Artifacts", 6)])
        job["completed_at"] = "2026-12-07T17:00:08Z"
        jobs.append(job)
        if attempts[platform] < 2:
            jobs.append(dict(deepcopy(job), run_attempt=2, id=len(jobs) + 1))
        for prefix, tick in [("identity-", 2), ("", 6)]:
            artifacts.append({"name": f"artifacts-{prefix}{platform}", "id": len(artifacts) + 10,
                              "workflow_run": {"id": 13, "head_sha": run["head_sha"],
                                               "repository_id": 91, "head_repository_id": 91},
                              "expired": False, "digest": "sha256:" + "b" * 64,
                              "created_at": step("", tick)["started_at"]})
    for arch in ["x86_64", "arm64"]:
        smoke = step(f"Smoke macOS ({arch})", 10)
        jobs.append(dict(smoke, id=len(jobs) + 1, run_id=13, run_attempt=2, head_sha=run["head_sha"],
                         steps=[step("Download universal macOS artifact", 10),
                                step("Native clean-runner startup smoke", 12)]))
    return run, jobs, artifacts, attempts


class ProducerTests(unittest.TestCase):
    def test_partial_retry_keeps_original_attempt_and_job(self):
        result = evidence(*sample())
        self.assertEqual(2, result["linux"]["attempt"])
        self.assertEqual(1, result["windows"]["attempt"])
        self.assertEqual(2, len(result["macos"]["startup_jobs"]))

    def test_unrelated_failed_missing_edited_and_duplicate_records(self):
        for change in (
            lambda r, j, a, m: r.update(path="other.yml"),
            lambda r, j, a, m: r["repository"].update(full_name="example/other"),
            lambda r, j, a, m: j[0].update(head_sha="b" * 40),
            lambda r, j, a, m: j[0].update(run_id=14),
            lambda r, j, a, m: j[1].update(conclusion="failure"),
            lambda r, j, a, m: j.pop(),
            lambda r, j, a, m: j[-1]["steps"][1].update(conclusion="skipped"),
            lambda r, j, a, m: j[0]["steps"][1].update(conclusion="cancelled"),
            lambda r, j, a, m: j[2].update(started_at="2026-12-07T17:00:00Z"),
            lambda r, j, a, m: m.update(windows=2),
            lambda r, j, a, m: m.update(macos=3),
            lambda r, j, a, m: a.pop(),
            lambda r, j, a, m: a.append(a[0]),
            lambda r, j, a, m: a[1].update(id=a[0]["id"]),
            lambda r, j, a, m: a[0]["workflow_run"].update(id=15),
            lambda r, j, a, m: a[0].update(expired=True),
            lambda r, j, a, m: a[0].update(created_at="2026-12-07T17:00:44Z"),
            lambda r, j, a, m: a[0].update(digest="sha256:???"),
        ):
            inputs = sample()
            change(*inputs)
            with self.subTest(line=change.__code__.co_firstlineno), self.assertRaises(HostEvidenceError):
                evidence(*inputs)

    def test_archive_digest_and_member_bytes_both_required(self):
        stream = BytesIO()
        with zipfile.ZipFile(stream, "w") as archive:
            archive.writestr("a.zip", b"original")
        item = {"digest": "sha256:" + hashlib.sha256(stream.getvalue()).hexdigest()}
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "a.zip"
            path.write_bytes(b"original")
            verify_archive(stream, item, {"a.zip": path})
            with self.assertRaises(HostEvidenceError):
                verify_archive(stream, item, {"b.zip": path})
            path.write_bytes(b"modified")
            with self.assertRaises(HostEvidenceError):
                verify_archive(stream, item, {"a.zip": path})
            with self.assertRaises(HostEvidenceError):
                verify_archive(stream, {"digest": "sha256:" + "0" * 64}, {"a.zip": path})


if __name__ == "__main__":
    unittest.main()
