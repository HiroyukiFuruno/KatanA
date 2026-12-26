"""PR に提出する検査記録の境界検査。"""
from copy import deepcopy
import unittest
from datetime import datetime, timezone

from binding import OWNER_ID, REPO
from plan import steps
from receipt import MARK, DAY, choose, digest, report

NOW = 1800000000
TARGET = {"repo": REPO, "pr": 22, "base": "a"*40, "head": "b"*40, "tree": "c"*40,
          "inputs": {"Cargo.lock": digest(b"lock")}, "plan": digest(b"steps")}


def example():
    totals = dict(passed=3000, failed=0, ignored=11)
    return {
        "target": deepcopy(TARGET),
        "start": NOW-1300, "end": NOW-12,
        "tools": dict(arch="arm64", system="27.2", python="3.14.3", just="1.59.0",
                      rust="1.100.1", coverage="1.99.1", llvm="0.9.1", sweep="0.8.0"),
        "results": [dict(phase=name, exit=0, elapsed_ms=13, sha256=digest(name.encode())) for name, _ in steps()],
        "measured": dict(workspace=totals.copy(), harness=dict(totals, passed=58, ignored=0), coverage=totals.copy(),
                         inventory=digest(b"test"), frames=[digest(str(i).encode()) for i in range(13)],
                         document="100%"),
    }


def comment(value=None):
    date = datetime.fromtimestamp(NOW-10, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return {"id": 123, "user": {"login": "yukiyukiyukihiro", "id": OWNER_ID, "type": "User"},
            "created_at": date, "updated_at": date, "body": report(value or example())}


class TestReceipt(unittest.TestCase):
    def test_one_unedited_result(self):
        c = comment()
        self.assertEqual(choose([{"body": "discussion"}, c], TARGET, NOW), (c, example()))
        self.assertEqual(choose([comment(example() | {"start": NOW-DAY})], TARGET, NOW)[0]["id"], 123)

    def test_fallback_on_bad_metadata(self):
        c = comment()
        for variant in ([], [c,c], [c,dict(c,id=124)], [dict(c, updated_at="edited")],
                        [dict(c,user={"login": "visitor", "id": 1, "type": "User"})],
                        [dict(c,user={"login": "yukiyukiyukihiro", "id": OWNER_ID, "type": "Bot"})],
                        [dict(c,user={"login": "HiroyukiFuruno", "id": 1, "type": "User"})],
                        [dict(c,user={"login": "yukiyukiyukihiro", "id": "58550284", "type": "User"})],
                        [dict(c,body=c["body"]+" ")], [dict(c,id=True)],
                        [dict(c,body=c["body"].replace("Apple Silicon", "Other"))],
                        [dict(c,body=c["body"].replace('"start":', '"start":1,"start":'))],
                        [dict(c,body=MARK+'{"a":0,"a":1}')]):
            with self.assertRaises(ValueError):
                choose(variant, TARGET, NOW)

    def test_target_fields_are_bound(self):
        for name in TARGET:
            changed = example()
            changed["target"][name] = "changed"
            with self.subTest(name=name), self.assertRaises(ValueError):
                choose([comment(changed)], TARGET, NOW)

    def test_changed_execution(self):
        for mutate in (
            lambda p: p.update(start=NOW-DAY-1), lambda p: p.update(end=NOW-1),
            lambda p: p.update(start=p["end"]), lambda p: p.update(extra="raw logs"),
            lambda p: p["tools"].update(arch="x86_64"), lambda p: p["tools"].update(coverage="1.90.0"),
            lambda p: p["tools"].update(llvm="0.1.0"), lambda p: p["tools"].update(rust="0.0"),
            lambda p: p["results"].pop(), lambda p: p["results"].reverse(),
            lambda p: p["results"][1].update(exit=1), lambda p: p["results"][2].update(exit=False),
            lambda p: p["results"][0].update(sha256="bad"),
            lambda p: p["results"][0].update(elapsed_ms=10**9),
            lambda p: p["measured"]["frames"].pop(),
            lambda p: p["measured"].update(document="99%"),
            lambda p: p["measured"]["coverage"].update(failed=1),
            lambda p: p["measured"]["workspace"].update(passed=2670),
            lambda p: p["measured"]["coverage"].update(ignored=12),
            lambda p: p["measured"]["harness"].update(passed=57),
            lambda p: p["measured"]["coverage"].update(passed=2660),
            lambda p: p["tools"].update(system="26.7"),
            lambda p: p["tools"].update(rust="1.99.1"),
            lambda p: p["tools"].update(just="1.1.0"),
        ):
            data = example()
            mutate(data)
            with self.assertRaises(ValueError):
                choose([comment(data)], TARGET, NOW)

    def test_stale_comment_and_replayed_id(self):
        with self.assertRaises(ValueError):
            choose([comment()], TARGET, NOW + DAY)
        with self.assertRaises(ValueError):
            choose([comment(), {"id": 123}], TARGET, NOW)


if __name__ == "__main__":
    unittest.main()
