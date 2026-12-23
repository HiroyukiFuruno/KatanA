#[test]
fn ast_linter_shared_kal_rules() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let _lock = KAL_CURRENT_DIR_LOCK.lock().expect("Test requirement");
    let _guard = CurrentDirGuard::enter(root);
    katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();
}

#[test]
fn ast_linter_icon_sync() {
    use katana_linter::rules::domains::assets::IconsSyncOps;
    let all_violations =
        IconsSyncOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "icon-sync",
        "Fix: Synchronize SVG files in assets/icons/ with define_icons! macro by ensuring 1-to-1 matching across all themes.",
        &all_violations,
    );
}

#[test]
fn ast_linter_svg_colors() {
    use katana_linter::rules::domains::assets::SvgOps;
    let all_violations =
        SvgOps::lint_svg_colors(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "svg-colors",
        "Fix: SVGs must not have invalid colors (only #FFFFFF or currentColor allowed) and must have at least one fill or stroke attribute to prevent blackout.",
        &all_violations,
    );
}

#[test]
fn ast_linter_markdown_heading_pairs_match() {
    let all_violations =
        MarkdownOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "markdown-heading-structure",
        "Fix: Keep each *.md and corresponding .ja/_ja markdown file aligned by heading count and heading levels.",
        &all_violations,
    );
}

#[test]
fn ast_linter_changelog_contains_current_workspace_version() {
    let all_violations =
        ChangelogOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "changelog-version-sync",
        "Fix: Add a `## [x.y.z]` release heading to CHANGELOG.md that matches workspace.package.version in Cargo.toml.",
        &all_violations,
    );
}

#[test]
fn ast_linter_windows_msi_packaging_uses_current_version() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = ReleaseScriptOps::lint_windows_msi_packaging(root);
    ViolationReporterOps::panic(
        "release-script-windows-msi-version",
        "Fix: Windows packaging must remove stale MSI files and copy only the MSI matching the current Cargo version.",
        &all_violations,
    );
}

#[test]
fn ast_linter_release_automation_has_no_ci_bypass_markers() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = ReleaseScriptOps::lint_ci_integrity(root);
    ViolationReporterOps::panic(
        "no-skip-ci-marker",
        "Fix: release-ci-integrity forbids CI bypass markers in scripts/release/** and .github/workflows/**.",
        &all_violations,
    );
}

#[test]
fn ast_linter_update_check_error_display_is_localized() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = UpdateCheckOps::lint(root);
    ViolationReporterOps::panic(
        "no-raw-update-check-error-display",
        "Fix: update check errors must be displayed through update_check_error_* i18n messages.",
        &all_violations,
    );
}
