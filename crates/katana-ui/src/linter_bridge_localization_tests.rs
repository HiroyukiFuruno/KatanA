#[test]
fn severity_helpers_cover_all_supported_values() {
    assert_eq!(
        MarkdownLinterBridgeOps::default_severity(Severity::Error),
        DiagnosticSeverity::Error
    );
    assert_eq!(
        MarkdownLinterBridgeOps::default_severity(Severity::Warning),
        DiagnosticSeverity::Warning
    );
    assert_eq!(
        MarkdownLinterBridgeOps::default_severity(Severity::Info),
        DiagnosticSeverity::Info
    );
    assert_eq!(
        MarkdownLinterBridgeOps::configured_severity(&RuleSeverity::Ignore),
        None
    );
    assert_eq!(
        MarkdownLinterBridgeOps::configured_severity(&RuleSeverity::Warning),
        Some(DiagnosticSeverity::Warning)
    );
    assert_eq!(
        MarkdownLinterBridgeOps::configured_severity(&RuleSeverity::Error),
        Some(DiagnosticSeverity::Error)
    );
}

#[test]
fn rule_description_uses_kml_locale_aware_api() {
    let meta = md001_meta();

    assert_eq!(
        MarkdownLinterBridgeOps::rule_description_for_language(&meta, "en"),
        meta.description
    );
    assert_ne!(
        MarkdownLinterBridgeOps::rule_description_for_language(&meta, "ja"),
        meta.description
    );
}

#[test]
fn rule_description_uses_current_katana_language() {
    let meta = md001_meta();
    let previous_language = crate::i18n::I18nOps::get_language();
    crate::i18n::I18nOps::set_language("en");

    assert_eq!(
        MarkdownLinterBridgeOps::rule_description(&meta),
        meta.description
    );

    crate::i18n::I18nOps::set_language(&previous_language);
}

#[test]
fn unsupported_rule_description_language_uses_kml_fallback() {
    let meta = md001_meta();

    assert_eq!(
        MarkdownLinterBridgeOps::rule_description_for_language(&meta, "unsupported"),
        meta.description
    );
}
