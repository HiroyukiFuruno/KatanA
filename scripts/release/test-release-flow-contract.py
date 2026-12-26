#!/usr/bin/env python3
"""Verify that local and release gates have one owner each."""

from __future__ import annotations

from release_flow_fixtures import run_readiness_routing, ROOT, unittest, verify_document_phase_order, verify_release_guidance, verify_workflow
from release_flow_publication import PublicationCases
from publication_caller_cases import PublicationCallerCases
from release_flow_readiness import ReadinessCases
from release_flow_preflight import PreflightCases
from release_flow_archives import ArchivesCases
from release_flow_guidance import GuidanceCases

class WorkflowContractTests(
    PublicationCallerCases,
    PublicationCases,
    ReadinessCases,
    PreflightCases,
    ArchivesCases,
    GuidanceCases,
    unittest.TestCase,
):
    pass



def main() -> None:
    lefthook = (ROOT / "lefthook.yml").read_text(encoding="utf-8")
    tests = (ROOT / "just/tests.just").read_text(encoding="utf-8")
    maintenance = (ROOT / "just/maintenance.just").read_text(encoding="utf-8")
    check_pr_ready = (ROOT / "scripts/release/check-pr-ready.sh").read_text(encoding="utf-8")
    build_workflow = (ROOT / ".github/workflows/build-and-release.yml").read_text(encoding="utf-8")
    readiness_workflow = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
    impl_release = (ROOT / ".agents/workflows/impl-release.md").read_text(encoding="utf-8")
    release_skill = (ROOT / ".agents/skills/impl-release/SKILL.md").read_text(encoding="utf-8")

    assert "run: just lint-impacted" in lefthook
    assert "run: just lint\n" not in lefthook
    assert "pre-push: check\n" in tests
    assert "pre-push: check-full" not in tests
    assert "run: python3 scripts/release/run-owned-push-check.py" in lefthook
    assert "preflight.sh" in check_pr_ready
    verify_workflow(build_workflow)
    verify_document_phase_order(build_workflow)
    verify_workflow(readiness_workflow)
    verify_release_guidance(impl_release, release_skill)
    assert "check-platforms" in tests
    assert "coverage" in tests
    assert "check-full:" in maintenance
    assert "coverage" in maintenance
    assert "check-platforms" in maintenance
    assert "release/vX.Y.Z" in impl_release
    assert "feature/vX.Y.Z-taskN" not in impl_release
    assert "git reset --soft" not in impl_release
    assert "Draft PR" in impl_release
    assert "P0/P1" in impl_release
    assert "Ready for review" in impl_release
    assert "gh pr merge --merge" in impl_release
    assert "--delete-branch" not in impl_release
    print("OK: release flow ownership contract passed")


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(WorkflowContractTests)
    if not unittest.TextTestRunner().run(suite).wasSuccessful():
        raise SystemExit(1)
    main()
