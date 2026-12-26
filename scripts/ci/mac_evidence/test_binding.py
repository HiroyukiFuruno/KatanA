import copy
import unittest

from binding import bind

SHA = "a" * 40
BASE = "b" * 40
TREE = "c" * 40
MERGE = "d" * 40
REPO = "yukiyukiyukihiro/KatanA"


def commit(sha=SHA, tree=TREE, parents=None):
    value = {"sha": sha, "commit": {"tree": {"sha": tree}}}
    if parents is not None:
        value["parents"] = [{"sha": parent} for parent in parents]
    return value


def pull(draft=False, state="open", merged=False, merge=MERGE):
    return {"number": 7, "state": state, "draft": draft, "merged": merged,
            "merge_commit_sha": merge, "user": {"login": "yukiyukiyukihiro", "id": 58550284},
            "base": {"ref": "master", "sha": BASE, "repo": {"full_name": REPO}},
            "head": {"ref": "release/ci-macos-local-343", "sha": SHA,
                     "repo": {"full_name": REPO}}}


class BindingTests(unittest.TestCase):
    def test_collect_binds_draft_and_exact_commit(self):
        record = commit()
        self.assertEqual(bind("collect", 7, pull(draft=True), BASE, SHA, record,
                              copy.deepcopy(record), checkout_tree=TREE),
                         {"repo": REPO, "pr": 7, "base": BASE, "head": SHA, "tree": TREE})

    def test_ready_pull_request_binds(self):
        record = commit()
        revision = commit(MERGE, TREE, [BASE, SHA])
        self.assertEqual(bind("pull_request", 7, pull(), BASE, SHA, record, revision,
                              checkout_tree=TREE)["head"], SHA)

    def test_merged_push_requires_ordered_parents(self):
        revision = commit(MERGE, TREE, [BASE, SHA])
        self.assertEqual(bind("push", 7, pull(state="closed", merged=True), BASE, SHA,
                              commit(), revision, checkout_tree=TREE)["pr"], 7)

    def test_invalid_cases_fail_closed(self):
        cases = [
            ("collect", pull(), commit(), commit()),
            ("pull_request", pull(draft=True), commit(), commit()),
            ("push", pull(state="closed", merged=True), commit(), commit(MERGE, TREE, [SHA, BASE])),
        ]
        for event, pr, head_commit, revision in cases:
            with self.subTest(event=event), self.assertRaises(ValueError):
                bind(event, 7, pr, BASE, SHA, head_commit, revision, checkout_tree=TREE)

    def test_repository_owner_refs_and_tree_are_bound(self):
        revision = commit(MERGE, TREE, [BASE, SHA])
        renamed = pull()
        renamed["user"]["login"] = "renamed-owner"
        self.assertEqual(bind("pull_request", 7, renamed, BASE, SHA, commit(), revision,
                              checkout_tree=TREE)["head"], SHA)
        for mutation in (
            {"user": {"login": "yukiyukiyukihiro", "id": 1}},
            {"user": {"login": "HiroyukiFuruno"}},
            {"user": {"login": "yukiyukiyukihiro", "id": "58550284"}},
            {"user": {"login": "yukiyukiyukihiro"}},
            {"base": {"ref": "main", "sha": BASE, "repo": {"full_name": REPO}}},
            {"head": {"ref": "feature/nope", "sha": SHA, "repo": {"full_name": REPO}}},
        ):
            pr = pull()
            pr.update(mutation)
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                bind("pull_request", 7, pr, BASE, SHA, commit(), revision, checkout_tree=TREE)
        with self.assertRaises(ValueError):
            bind("pull_request", 7, pull(), BASE, SHA, commit(tree="e" * 40), revision, checkout_tree=TREE)

    def test_push_requires_pr_merge_sha_and_base_parent(self):
        revision = commit(MERGE, TREE, [BASE, SHA])
        for change in ({"merge_commit_sha": "e" * 40}, {"base": {"ref": "master", "sha": "e" * 40,
                                                                    "repo": {"full_name": REPO}}}):
            pr = pull(state="closed", merged=True)
            pr.update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                bind("push", 7, pr, BASE, SHA, commit(), revision, checkout_tree=TREE)


if __name__ == "__main__":
    unittest.main()
