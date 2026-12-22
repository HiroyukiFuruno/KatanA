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
