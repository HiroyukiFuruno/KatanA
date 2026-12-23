#[test]
fn ast_linter_font_normalization() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    AstLinterOps::run(
        "font-normalization",
        "Fix: Use `NormalizeFonts` from `font_loader` instead of raw `FontDefinitions::default()`/`::empty()`.",
        &target_crates(root),
        FontNormalizationOps::lint,
    );
}

#[test]
fn ast_linter_no_unused_theme_colors() {
    let all_violations =
        UnusedThemeColorOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "unused-theme-colors",
        "Fix: A theme color property is defined in `ThemeColors` but never accessed in UI code. Please use it or remove it.",
        &all_violations,
    );
}

#[test]
fn ast_linter_no_hardcoded_colors() {
    let all_violations =
        HardcodedColorOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "hardcoded-colors",
        "Fix: A hardcoded UI color was found. Map it to a property in `ThemeColors` and use `theme_bridge::rgb_to_color32`.",
        &all_violations,
    );
}

#[test]
fn ast_linter_theme_builder_enforcement() {
    let all_violations =
        ThemeBuilderOps::lint(LinterFileOps::workspace_root().expect("Test requirement"));
    ViolationReporterOps::panic(
        "theme-builder-enforcement",
        "Fix: Theme presets must use `ThemePresetBuilder::new(...)` to enforce DRY design. Do not instantiate `PresetColorData` directly.",
        &all_violations,
    );
}
