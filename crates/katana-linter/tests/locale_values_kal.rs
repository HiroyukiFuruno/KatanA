use katana_linter::rules::domains::locales::values::LocaleValueOps;
use std::collections::BTreeMap;
use std::path::Path;

fn compare(actual: &str, english: &str) -> Vec<katana_linter::Violation> {
    LocaleValueOps::compare_locale_values(
        Path::new("locale.json"),
        &BTreeMap::from([(String::from("menu.save"), String::from(english))]),
        &BTreeMap::from([(String::from("menu.save"), String::from(actual))]),
    )
}

#[test]
fn value_validation_reports_pseudo_translation_before_other_checks() {
    let violations = compare("[TODO-ja] Save 😀", "[TODO-ja] Save 😀");

    assert_eq!(violations.len(), 1);
    assert!(
        violations[0]
            .message
            .contains("pseudo-translation placeholder")
    );
}

#[test]
fn value_validation_reports_emoji_before_untranslated_value() {
    let violations = compare("Save 😀", "Save 😀");

    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.contains("embedded emoji/icon"));
}

#[test]
fn value_validation_reports_untranslated_values() {
    let violations = compare("Save", "Save");

    assert_eq!(violations.len(), 1);
    assert!(
        violations[0]
            .message
            .contains("identical to English baseline")
    );
}

#[test]
fn value_validation_ignores_missing_actual_values() {
    let violations = LocaleValueOps::compare_locale_values(
        Path::new("locale.json"),
        &BTreeMap::from([(String::from("menu.save"), String::from("Save"))]),
        &BTreeMap::new(),
    );

    assert!(violations.is_empty());
}
