"""候補検査と実公開を区別する。"""
import importlib
import unittest

from publication_jobs import verify_run

fixtures = importlib.import_module("test-postpublication-run-admission")
run_record = fixtures.run_record
jobs_record = fixtures.jobs_record
SOURCE = fixtures.SOURCE


class PublicationSteps(unittest.TestCase):
    def test_verified_candidate_alone_is_not_a_publication(self):
        jobs = jobs_record()
        publish = next(job for job in jobs if job["name"] == "Publish Release")
        publish["steps"] = [{"name": "Stage verified candidate for a publication retry", "conclusion": "success"}]
        with self.assertRaisesRegex(ValueError, "version generation"):
            verify_run(run_record(), [{"jobs": jobs}], SOURCE)
        jobs.append(dict(publish, id=99, name="Generate reviewed version", conclusion="skipped", steps=[]))
        with self.assertRaisesRegex(ValueError, "source CI"):
            verify_run(run_record(), [{"jobs": jobs}], SOURCE)
        jobs.append(dict(publish, id=100, name="Confirm merged source CI", steps=[]))
        with self.assertRaisesRegex(ValueError, "publication step"):
            verify_run(run_record(), [{"jobs": jobs}], SOURCE)

        for name in ("Verify generated publication identities", "Create or Update GitHub Release",
                     "Attest Artifacts"):
            publish["steps"].append({"name": name, "status": "completed", "conclusion": "success"})
        publish["steps"][0]["conclusion"] = "skipped"
        verify_run(run_record(), [{"jobs": jobs}], SOURCE)


if __name__ == "__main__":
    unittest.main()
