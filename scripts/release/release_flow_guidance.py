from __future__ import annotations

from release_flow_fixtures import ROOT, verify_document_phase_order, verify_release_guidance, verify_workflow


class GuidanceCases:
    def test_real_workflow_requires_automatic_quality_and_all_assets_before_publication(self) -> None:
        workflow = (ROOT / ".github/workflows/build-and-release.yml").read_text(encoding="utf-8")
        verify_document_phase_order(workflow)
        for altered in (
            workflow.replace("--automated-release", "--release-artifact-pending"),
            workflow.replace(" automated-release --root .", " source --root ."),
            workflow.replace("--scope automated-release", "--scope katana-host"),
            workflow.replace("needs: [preflight, source_ci, build_macos, smoke_macos, build_linux, build_windows]", "needs: preflight"),
            workflow.replace("      - name: Verify downloaded publication executable identities", "      - name: Early unsafe publication\n        run: gh release upload v0.22.42 bad.zip\n      - name: Verify downloaded publication executable identities"),
        ):
            with self.assertRaises(ValueError):
                verify_document_phase_order(altered)

    def test_manual_readiness_before_push_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            verify_release_guidance("`./scripts/release/check-pr-ready.sh X.Y.Z` を実行し", "")

    def test_old_squash_skill_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            verify_release_guidance("通常pushのpre-push hook", "1コミットに圧縮")

    def test_hook_owned_guidance_is_valid(self) -> None:
        verify_release_guidance("通常pushのpre-push hook", "検証済み通常コミット")

    def test_single_readiness_entrypoint_is_valid(self) -> None:
        verify_workflow("  - run: ./scripts/release/check-pr-ready.sh 0.22.42\n")

    def test_direct_recipe_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            verify_workflow("  - name: Duplicate\n    run: just release-preflight\n")

    def test_multiline_direct_script_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            verify_workflow("    run: |\n      ./scripts/release/check-pr-ready.sh\n      bash scripts/release/preflight.sh\n")

    def test_comments_and_other_step_fields_are_not_commands(self) -> None:
        verify_workflow("    run: echo ok # never use release-preflight\n  - name: next\n    env:\n      NOTE: release-preflight\n")
