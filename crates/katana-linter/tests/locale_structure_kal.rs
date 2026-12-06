use katana_linter::JsonNodeKind;
use katana_linter::rules::domains::locales::structure::LocaleStructureOps;

#[test]
fn build_locale_baseline_returns_shapes_placeholders_and_english_values() {
    let fixture = tempfile::tempdir().expect("create locale fixture");
    let ja_path = fixture.path().join("ja.json");
    let en_path = fixture.path().join("en.json");
    std::fs::write(
        &ja_path,
        r#"{"status":{"saved":"\u4fdd\u5b58\u6e08\u307f {name}"}}"#,
    )
    .expect("write Japanese locale");
    std::fs::write(&en_path, r#"{"status":{"saved":"Saved {name}"}}"#)
        .expect("write English locale");

    let (shape, placeholders, values) =
        LocaleStructureOps::build_locale_baseline(&ja_path, &en_path).expect("matching locales");

    assert_eq!(shape.get("status.saved"), Some(&JsonNodeKind::String));
    assert_eq!(
        placeholders.get("status.saved").map(|items| items.len()),
        Some(1)
    );
    assert_eq!(
        values.get("status.saved"),
        Some(&"Saved {name}".to_string())
    );
}

#[test]
fn build_locale_baseline_preserves_parse_errors() {
    let fixture = tempfile::tempdir().expect("create locale fixture");
    let ja_path = fixture.path().join("ja.json");
    let en_path = fixture.path().join("en.json");
    std::fs::write(&ja_path, "not json").expect("write invalid locale");
    std::fs::write(&en_path, "{}").expect("write English locale");

    let violations = LocaleStructureOps::build_locale_baseline(&ja_path, &en_path)
        .expect_err("invalid JSON should be reported");

    assert!(!violations.is_empty());
}
