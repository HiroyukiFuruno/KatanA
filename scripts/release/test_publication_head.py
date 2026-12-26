"""公開直前の競合・別実行・重複公開を拒否する。"""
import importlib
import unittest

from test_ci_run_admission import REPO, SHA, run_record

check = importlib.import_module("assert-publication-head").check


def candidate():
    run = run_record()
    receipt = dict(source_commit=SHA, repository=REPO, workflow=run["path"], run_id=42, run_attempt=2)
    runs = [dict(event="push", headSha=SHA, createdAt="2026-12-22T07:38:09Z", databaseId=42)]
    return dict(receipt=receipt, source=SHA, master=SHA, latest=run, runs=runs, refs=[], tag="v0.22.52", force=False)


class PublicationHead(unittest.TestCase):
    def test_same_merge(self):
        check(**candidate())

    def test_stale_and_wrong_identity(self):
        data = candidate()
        newer = dict(data["runs"][0], databaseId=43, event="workflow_dispatch")
        for changes in ({"master": "b"*40}, {"source": "b"*40}, {"runs": []},
                        {"latest": dict(run_record(), conclusion="failure")},
                        {"latest": dict(run_record(), run_attempt=3)},
                        {"receipt": dict(data["receipt"], repository="another/project")},
                        {"receipt": dict(data["receipt"], repository="HiroyukiFuruno/KatanA")},
                        {"runs": data["runs"] + [newer]}, {"refs": {}}):
            with self.subTest(fields=list(changes)), self.assertRaises(ValueError):
                check(**(data | changes))

    def test_existing_tag_only_by_explicit_force_on_same_commit(self):
        ref = {"ref": "refs/tags/v0.22.52", "object": {"sha": SHA}}
        data = candidate() | {"refs": [ref]}
        with self.assertRaises(ValueError):
            check(**data)
        data["force"] = True
        check(**data)
        ref["object"]["sha"] = "b"*40
        with self.assertRaises(ValueError):
            check(**data)


if __name__ == "__main__":
    unittest.main()
