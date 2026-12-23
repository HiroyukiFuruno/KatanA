from __future__ import annotations

from release_flow_fixtures import readiness_source, ROOT, run_readiness_routing


class ArchivesCases:
    def test_post_release_automatic_route_retains_existing_published_release_guard(self) -> None:
        check_pr_ready = readiness_source()
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(
            encoding="utf-8"
        )
        self.assertIn(
            "--post-release-host) TASK_GATE_MODE=\"post-release-host\" ;;",
            check_pr_ready,
        )
        self.assertIn(
            'if [[ "$TASK_GATE_MODE" == "post-release-evidence" || '
            '"$TASK_GATE_MODE" == "post-release-host" || "$TASK_GATE_MODE" == "post-release-automated" ]]; then',
            check_pr_ready,
        )
        self.assertIn('gh release view "v${TARGET_VERSION}"', check_pr_ready)
        self.assertIn('"v${TARGET_VERSION} draft=false prerelease=false"', check_pr_ready)
        self.assertIn('KATANA_OPENSPEC_TASK_GATE="$TASK_GATE_MODE" ./scripts/release/preflight.sh', check_pr_ready)
        self.assertEqual(run_readiness_routing(readiness, "release/v0.22.42-public-release-evidence"),
                         ["0.22.42", "--post-release-automated"])

    def test_only_exact_fixed_release_evidence_branch_uses_post_automated(self) -> None:
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        for branch, version in (
            ("release/v0.22.42", "0.22.42"),
            ("release/v0.22.420-public-release-evidence", "0.22.420"),
            ("release/v0.22.42-public-release-evidence-extra", "0.22.42"),
            ("release/v0.22.42-public-release-evidence/task", "0.22.42"),
            ("release/v0.22.42-PUBLIC-release-evidence", "0.22.42"),
            ("release/v0.22.42-public-release-evidenc", "0.22.42"),
            ("feature/v0.22.42-public-release-evidence", "0.22.42"),
            ("docs/v0.22.42-public-release-evidence-extra", "0.22.42"),
            ("master", "0.22.42"),
        ):
            with self.subTest(branch=branch):
                expected = "--automated-release" if version == "0.22.42" else "--pr-bootstrap"
                self.assertEqual(run_readiness_routing(readiness, branch), [version, expected])

    def test_exact_v43_evidence_route_reuses_existing_post_release_mode(self) -> None:
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        self.assertEqual(run_readiness_routing(readiness, "release/v0.22.43-public-release-evidence"),
                         ["0.22.43", "--post-release-evidence"])
        for branch in ("release/v0.22.43", "release/v0.22.43-public-release-evidence-extra",
                       "release/v0.22.43-PUBLIC-release-evidence", "release/v0.22.45-public-release-evidence"):
            with self.subTest(branch=branch):
                self.assertEqual(run_readiness_routing(readiness, branch)[1], "--pr-bootstrap")

    def test_v43_scope_check_follows_stable_release_guard(self) -> None:
        source = (ROOT / "scripts/release/check-pr-ready.sh").read_text(encoding="utf-8")
        call = "python3 -B scripts/release/check-v043-postpublication-scope.py"
        self.assertEqual(source.count(call), 2)
        self.assertLess(source.index('if [[ "$RELEASE_STATE" !='), source.index(call))
        self.assertLess(source.index(call), source.index("# 7. Run preflight"))
        self.assertIn('"$TARGET_VERSION" == "0.22.43" && "$TASK_GATE_MODE" == "post-release-evidence"', source)

    def test_exact_v44_evidence_route_preserves_scope_and_other_branches(self) -> None:
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        self.assertEqual(run_readiness_routing(readiness, "release/v0.22.44-public-release-evidence"),
                         ["0.22.44", "--post-release-evidence"])
        for branch in ("release/v0.22.44", "release/v0.22.44-public-release-evidence-extra",
                       "release/v0.22.44-PUBLIC-release-evidence", "release/v0.22.45-public-release-evidence"):
            with self.subTest(branch=branch):
                self.assertEqual(run_readiness_routing(readiness, branch)[1], "--pr-bootstrap")
        source = (ROOT / "scripts/release/check-pr-ready.sh").read_text(encoding="utf-8")
        route = 'if [[ "$CURRENT_BRANCH" == "release/v0.22.44-public-release-evidence" &&'
        self.assertLess(source.index('if [[ "$RELEASE_STATE" !='), source.index(route))
        self.assertLess(source.index(route), source.index("# 6. Branch naming"))
        self.assertIn('"$TARGET_VERSION" == "0.22.44" && "$TASK_GATE_MODE" == "post-release-evidence"', source)

    def test_legacy_docs_evidence_route_is_unchanged(self) -> None:
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        for branch in ("docs/v0.22.42-public-release-evidence", "docs/v0.22.41-public-release-evidence"):
            with self.subTest(branch=branch):
                self.assertEqual(run_readiness_routing(readiness, branch), ["0.22.42", "--post-release-evidence"])

    def test_readiness_checkout_keeps_recorded_build_commit_available(self) -> None:
        readiness = (ROOT / ".github/workflows/release-readiness.yml").read_text(encoding="utf-8")
        checkout = readiness.split("uses: actions/checkout@", 1)[1].split("      - uses:", 1)[0]
        self.assertIn("with:\n          fetch-depth: 0\n", checkout)
