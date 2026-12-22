#[test]
fn fix_document_returns_unchanged_content_when_linter_is_disabled() {
    let mut state = make_state();
    state.config.settings.settings_mut().linter.enabled = false;
    let content = "Text\n# Heading\nText\n";

    let result =
        MarkdownLinterBridgeOps::fix_document(&state, Path::new("doc.md"), content).unwrap();

    assert_eq!(result.applied_fixes, 0);
    assert_eq!(result.content, content);
}

#[test]
fn has_applicable_fix_depends_on_fix_info_not_metadata_flag() {
    let fix = katana_markdown_linter::rules::markdown::DiagnosticFix {
        start_line: 1,
        start_column: 1,
        end_line: 1,
        end_column: 1,
        replacement: "fixed".to_string(),
    };

    assert!(MarkdownLinterBridgeOps::has_applicable_fix(
        &diagnostic_with_fix(Some(fix))
    ));
    assert!(!MarkdownLinterBridgeOps::has_applicable_fix(
        &diagnostic_with_fix(None)
    ));
}

#[test]
fn has_applicable_fix_for_content_rejects_noop_fix() {
    let diagnostic = diagnostic_with_fix(Some(
        katana_markdown_linter::rules::markdown::DiagnosticFix {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 6,
            replacement: "alpha".to_string(),
        },
    ));

    assert!(!MarkdownLinterBridgeOps::has_applicable_fix_for_content(
        &diagnostic,
        Some("alpha\n")
    ));
}

#[test]
fn has_applicable_fix_for_content_rejects_missing_fix() {
    assert!(!MarkdownLinterBridgeOps::has_applicable_fix_for_content(
        &diagnostic_with_fix(None),
        Some("alpha\n")
    ));
}

#[test]
fn regression_linter_failure_preserves_diagnostic_but_hides_panic_payload() {
    let diagnostic = katana_markdown_linter::Error::new("invalid correction range");
    let rejected = MarkdownLinterBridgeOps::translate_fix_outcome(Ok(Err(diagnostic)));
    assert_eq!(rejected.unwrap_err(), "invalid correction range");

    let panic = catch_unwind(|| panic!("private document text"));
    let crashed = MarkdownLinterBridgeOps::translate_fix_outcome(panic);
    assert_eq!(crashed.unwrap_err(), "markdown linter fix panicked");
}

#[test]
fn regression_fix_document_applies_missing_final_newline_once() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".markdownlint.json"), r#"{"MD047": true}"#).unwrap();
    let mut state = make_workspace_state(&dir);
    state.config.settings.settings_mut().linter.enabled = true;
    let path = dir.path().join("doc.md");
    let fixed = MarkdownLinterBridgeOps::fix_document(&state, &path, "# Heading").unwrap();
    assert_eq!(fixed.content, "# Heading\n");
    assert_eq!(fixed.applied_fixes, 1);
    let repeated = MarkdownLinterBridgeOps::fix_document(&state, &path, &fixed.content).unwrap();
    assert_eq!(repeated.content, fixed.content);
    assert_eq!(repeated.applied_fixes, 0);
}
