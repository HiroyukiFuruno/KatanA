"""本番の版別処理で、作業漏れと公開後にしか得られない結果を区別する。"""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

RELEASE = Path(__file__).resolve().parent
CHANGE = "v0-22-51-dependency-refresh"
IDS = ["1.1", "1.2", "1.3", "2.1", "2.2", "2.3", "2.4", "2.5", "3.1"]
IDS.extend(f"4.{n}" for n in range(1, 12))


class Phase51Tests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        scripts = self.root / "scripts/release"
        scripts.mkdir(parents=True)
        for name in ("check-openspec-task-phase.py", "check-openspec-task-completion.py"):
            shutil.copyfile(RELEASE / name, scripts / name)
        self.tasks = self.root / "openspec/changes" / CHANGE / "tasks.md"
        self.tasks.parent.mkdir(parents=True)
        source = (RELEASE / "preflight.sh").read_text()
        dispatch = source[source.index("VERSION_DASHED=$("):source.index('success "All preflight')]
        self.script = "set -euo pipefail\nVERSION=$1\nTASK_GATE_MODE=$2\n" + (
            'error() { print -u2 -- "$*"; }\nsuccess() { print -- "$*"; }\n' + dispatch
        )

    def check(self, mode, allowed, version="0.22.51"):
        result = subprocess.run(
            ["zsh", "-c", self.script, "preflight", version, mode], cwd=self.root,
            text=True, capture_output=True, timeout=30,
        )
        self.assertEqual(result.returncode == 0, allowed, result.stdout + result.stderr)

    def write_tasks(self, pending):
        self.tasks.write_text("".join(
            f"- [{' ' if task in pending else 'x'}] {task} task\n" for task in IDS
        ) + "- [/] applied feedback\n")

    def test_only_later_evidence_can_remain(self):
        for mode, first in (("pr-bootstrap", 4), ("release-artifact-pending", 7),
                            ("post-release-evidence", 10), ("strict", 12)):
            with self.subTest(mode=mode):
                self.write_tasks({f"4.{n}" for n in range(first, 12)})
                self.check(mode, True)
                self.write_tasks({f"4.{first - 1}"})
                self.check(mode, False)

    def test_incomplete_implementation_missing_file_and_feedback_fail(self):
        self.check("pr-bootstrap", False)
        self.write_tasks({"1.3"})
        self.check("pr-bootstrap", False)
        self.write_tasks(set())
        complete = self.tasks.read_text()
        for value in (complete.split("\n", 1)[1], complete + "- [ ] unresolved\n",
                      complete + "- [x] 1.3 duplicate\n"):
            self.tasks.write_text(value)
            self.check("pr-bootstrap", False)
        self.tasks.write_text(complete)
        other = self.tasks.parent.with_name("v0-22-51-unbound")
        other.mkdir()
        (other / "tasks.md").write_text(complete)
        self.check("pr-bootstrap", False)

    def test_legacy_pr_and_publication_boundaries(self):
        cases = [
            ("0.22.38", "multi-format-document-viewer", "5.7", None),
            ("0.22.39", "office2pdf-official-intake", "3.1", "4.1"),
            ("0.22.40", "pptx-external-hyperlink-intake", "3.3", "5.1"),
            ("0.22.41", "document-viewer-defects", None, None),
        ]
        for version, suffix, pr, publish in cases:
            change = "v" + version.replace(".", "-") + "-" + suffix
            path = self.tasks.parent.with_name(change) / "tasks.md"
            path.parent.mkdir()
            path.write_text(f"- [ ] {pr or '1.1'} evidence\n")
            self.check("pr-bootstrap", bool(pr), version)
            self.check("release-artifact-pending", False, version)
            path.write_text(f"- [ ] {publish or '1.1'} evidence\n")
            self.check("release-artifact-pending", bool(publish), version)
            self.check("strict", False, version)
