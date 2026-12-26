from pathlib import Path
import base64
import json
import os
import re
import shutil
import shlex
import subprocess
import sys
import tempfile
import textwrap
import unittest

ROOT = Path(__file__).parents[2]


def readiness_source():
    root = ROOT / "scripts/release"
    checker = (root / "check-pr-ready.sh").read_text(encoding="utf-8")
    directive = 'source "$(dirname "$0")/resolve-readiness-target.sh"'
    if checker.count(directive) != 1:
        raise AssertionError("readiness target must be resolved once")
    return checker.replace(directive, (root / "resolve-readiness-target.sh").read_text(encoding="utf-8"))


def run_blocks(workflow: str) -> list[str]:
    lines = workflow.splitlines()
    blocks: list[str] = []
    for index, line in enumerate(lines):
        if line.lstrip().startswith("run:"):
            indent = len(line) - len(line.lstrip())
            body = [line]
            for following in lines[index + 1 :]:
                if not following.strip():
                    continue
                if len(following) - len(following.lstrip()) <= indent:
                    break
                body.append(following)
            blocks.append("\n".join(body))
    return blocks


def run_readiness_routing(workflow: str, branch: str) -> list[str]:
    commands = [block for block in run_blocks(workflow) if "./scripts/release/check-pr-ready.sh" in block]
    if len(commands) != 1:
        raise ValueError("readiness must have exactly one executable routing block")
    script = textwrap.dedent("\n".join(commands[0].splitlines()[1:]))
    with tempfile.TemporaryDirectory(prefix="katana-readiness-routing-") as temporary:
        root = Path(temporary)
        checker = root / "scripts/release/check-pr-ready.sh"
        checker.parent.mkdir(parents=True)
        checker.write_text('#!/usr/bin/env bash\nprintf \'%s\\0\' "$@" > "$ROUTING_CAPTURE"\n', encoding="utf-8")
        checker.chmod(0o755)
        (root / "Cargo.toml").write_text('version = "0.22.42"\n', encoding="utf-8")
        capture = root / "recorded-arguments"
        environment = {"PATH": os.environ["PATH"], "GITHUB_HEAD_REF": branch, "ROUTING_CAPTURE": str(capture)}
        result = subprocess.run(["bash", "-euo", "pipefail", "-c", script], cwd=root, env=environment,
                                check=False, capture_output=True, text=True, timeout=10)
        if result.returncode != 0:
            raise AssertionError(f"actual readiness routing failed: {result.stderr}")
        if not capture.is_file():
            raise AssertionError("actual readiness routing did not call its checker")
        return [value.decode() for value in capture.read_bytes().split(b"\0") if value]


def verify_workflow(workflow: str) -> None:
    for block in run_blocks(workflow):
        commands = "\n".join(
            line.split("#", 1)[0] for line in block.splitlines()
        )
        if "release-preflight" in commands or "scripts/release/preflight.sh" in commands:
            raise ValueError("check-pr-ready owns release preflight; do not run it twice")


def verify_release_guidance(workflow: str, skill: str) -> None:
    if "`./scripts/release/check-pr-ready.sh X.Y.Z` を実行し" in workflow:
        raise ValueError("normal push owns readiness; do not require a prior manual run")
    if "通常pushのpre-push hook" not in workflow:
        raise ValueError("release guidance must identify the normal push owner")
    if "1コミットに圧縮" in skill:
        raise ValueError("release skill must preserve ordinary reviewed commits")


def verify_document_phase_order(workflow: str) -> None:
    preflight = workflow.split("  build_macos:", 1)[0]
    publish = workflow.split("  publish:", 1)[1]
    if "--automated-release" not in preflight or " packaged-host " in preflight:
        raise ValueError("build preflight must use approved automatic quality without manual host evidence")
    automatic_gate = publish.find('check-document-fidelity-release-gate.py "${{ needs.preflight.outputs.version_bare }}" automated-release')
    asset_gate = publish.find("check-published-artifact-identity.py")
    public_commands = [publish.find(command) for command in
                       ("gh release edit", "gh release upload", "gh release create")]
    if automatic_gate < 0 or asset_gate < automatic_gate or any(position < 0 or asset_gate > position for position in public_commands):
        raise ValueError("automatic task and all-asset identity checks must succeed before public release")
    if "--scope automated-release --phase prepublish --build-manifests ." not in publish:
        raise ValueError("publication must verify all generated current-source payload identities")
    if " packaged-host " in publish or "--scope katana-host" in publish:
        raise ValueError("manual document QA cannot be an implicit publication prerequisite")
    if "needs: [preflight, source_ci, build_macos, smoke_macos, build_linux, build_windows]" not in publish:
        raise ValueError("publication must follow every build and native macOS smoke")


def verify_post_publication_artifact_route(workflow: str) -> None:
    step = re.search(
        r"(?ms)^      - name: Verify actual published release artifacts\n(.*?)(?=^      - |\Z)",
        workflow,
    )
    if step is None:
        raise ValueError("post-release readiness must execute actual published asset checks")
    body = step.group(1)
    required = (
        "if: github.head_ref == 'release/v0.22.42-public-release-evidence'",
        "repos/yukiyukiyukihiro/KatanA/commits/v0.22.42",
        'scripts/release/postpublication_run_admission.py --repository yukiyukiyukihiro/KatanA --source "$tag_commit" --version v0.22.42 --output "$work/run-admission.json"',
        "python3 -B scripts/release/test-postpublication-source-binding.py",
        "python3 -B scripts/release/test-published-git-source.py",
        "python3 -B scripts/release/test-postpublication-controller-scope.py",
        "python3 -B scripts/release/test-postpublication-run-admission.py",
        'gh run download "$build_run"',
        "--name artifacts-identity-macos --name artifacts-identity-linux --name artifacts-identity-windows",
        'record.get("github_run_id"), record.get("github_run_attempt"), record.get("provenance", {}).get("source_commit")',
        "(build_run, build_attempt, tag_commit)",
        "--scope automated-release --phase postpublication",
        '--assets "$work/assets"',
        '--build-manifests "$work/manifests"',
    )
    if any(marker not in body for marker in required) or "--version v0.22.42" not in body:
        raise ValueError("post-release artifacts must bind the actual tag, build run, and all five payloads")
    permission_match = re.search(r"(?ms)^permissions:\n((?:^  [^\n]+\n)+)", workflow)
    permissions = ({line.strip() for line in permission_match.group(1).splitlines()}
                   if permission_match else set())
    if permissions != {"contents: read", "actions: read", "pull-requests: read"}:
        raise ValueError("publication evidence needs only contents, Actions, and pull-request read access")
    if ('name: published-run-admission' not in workflow or
            'steps.actual_published_artifacts.outputs.admission_path' not in workflow):
        raise ValueError("post-publication job admission must retain its full run and attempt evidence")
    if "check-document-host" in body or "--scope katana-host" in body:
        raise ValueError("published artifact checks must not require manual document QA")
