#[test]
fn evaluate_document_applies_katana_severity_overrides() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"default": false, "MD001": true}"#,
    )
    .unwrap();
    let mut state = make_workspace_state(&dir);
    state
        .config
        .settings
        .settings_mut()
        .linter
        .rule_severity
        .insert("MD001".to_string(), RuleSeverity::Error);

    let diagnostics = MarkdownLinterBridgeOps::evaluate_document(
        &state,
        &dir.path().join("doc.md"),
        "# Title\n### Skipped\n",
    );
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.rule_id == "MD001")
        .unwrap();

    assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
    assert!(!MarkdownLinterBridgeOps::diagnostic_message(diagnostic).is_empty());
}

#[test]
fn evaluate_document_does_not_reenable_markdownlint_disabled_rule() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"default": false, "MD001": false}"#,
    )
    .unwrap();
    let mut state = make_workspace_state(&dir);
    state
        .config
        .settings
        .settings_mut()
        .linter
        .rule_severity
        .insert("MD001".to_string(), RuleSeverity::Warning);

    let diagnostics = MarkdownLinterBridgeOps::evaluate_document(
        &state,
        &dir.path().join("doc.md"),
        "# Title\n### Skipped\n",
    );

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.rule_id != "MD001")
    );
}

#[test]
fn evaluate_document_contains_linter_panic_boundary() {
    let state = make_state();
    let multibyte_line = "- [ ] \u{5bfe}\u{8c61}\u{30d0}\u{30fc}\u{30b8}\u{30e7}\u{30f3} 0.22.7 \u{306e}\u{5909}\u{66f4} ID \u{3068}\u{30b9}\u{30b3}\u{30fc}\u{30d7}\u{304c}\u{78ba}\u{8a8d}\u{3055}\u{308c}\u{3066}\u{3044}\u{308b}\u{3053}\u{3068}";

    let diagnostics = MarkdownLinterBridgeOps::evaluate_document(
        &state,
        &PathBuf::from("doc.md"),
        multibyte_line,
    );

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.rule_id != "MD013")
    );
}
