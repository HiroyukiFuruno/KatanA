mod japanese_source;
include!("ast_linter/mod.rs");
include!("ast_linter/shared_rules.rs");
include!("ast_linter/theme_rules.rs");
include!("ast_linter/source_rules.rs");
include!("ast_linter/integration_rules.rs");

#[test]
fn ast_linter_i18n_no_unused_keys() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let locale_dir = root.join("crates/katana-ui/locales");
    let all_violations = LocaleAudit::lint_unused_keys(root, &locale_dir);
    ViolationReporterOps::panic(
        "i18n-unused-keys",
        "Fix: The locale key is not referenced in any Rust source file. \
         Consider removing it to keep translations lean.",
        &all_violations,
    );
}

#[test]
fn ast_linter_i18n_no_duplicate_values() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let locale_dir = root.join("crates/katana-ui/locales");
    /* WHY: Only check the base locale (en.json) — duplicates there affect all languages. */
    let en_path = locale_dir.join("en.json");
    let all_violations = LocaleAudit::lint_duplicate_values_within_file(&en_path);
    ViolationReporterOps::panic(
        "i18n-duplicate-values",
        "Fix: The locale value appears in multiple sections. \
         Consider consolidating it into `common` to avoid maintaining the same \
         translation in multiple places.",
        &all_violations,
    );
}
