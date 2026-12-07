use katana_linter::rules::domains::locales::LocaleAudit;
use std::fs;

#[test]
fn unused_key_audit_checks_full_and_leaf_references() {
    let root = tempfile::tempdir().expect("create fixture root");
    let locale_dir = root.path().join("crates/app/locales");
    fs::create_dir_all(&locale_dir).expect("create locale directory");
    fs::write(
        locale_dir.join("en.json"),
        r#"{"menu":{"save":"Save","unused":"Unused label"}}"#,
    )
    .expect("write locale");
    fs::write(
        root.path().join("crates/app.rs"),
        "const SAVE_LABEL: &str = \"save\";",
    )
    .expect("write Rust source");

    let violations = LocaleAudit::lint_unused_keys(root.path(), &locale_dir);

    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.contains("menu.unused"));
}

#[test]
fn duplicate_value_audit_reports_cross_section_values_only() {
    let root = tempfile::tempdir().expect("create fixture root");
    let locale_file = root.path().join("en.json");
    fs::write(
        &locale_file,
        r#"{
            "common": {"canonical": "Shared canonical label"},
            "menu": {"first": "Repeated descriptive label", "second": "Repeated descriptive label"},
            "dialog": {"first": "Repeated descriptive label", "shared": "Shared canonical label"}
        }"#,
    )
    .expect("write locale");

    let violations = LocaleAudit::lint_duplicate_values_within_file(&locale_file);

    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.contains("Repeated descriptive label"));
    assert!(violations[0].message.contains("menu.first"));
    assert!(violations[0].message.contains("dialog.first"));
}
