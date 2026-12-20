use super::*;

#[test]
fn test_migration_0_1_2_to_0_1_3_all_fields_missing() {
    assert_eq!(Migration0_1_2.version(), "0.1.2");
    let new_json = Migration0_1_2.migrate(json!({}));
    assert_eq!(new_json.get("version").unwrap(), "0.1.3");
    assert_eq!(nested_string(&new_json, &["theme", "theme"]), "dark");
    assert_eq!(nested_string(&new_json, &["font", "family"]), "monospace");
    assert_eq!(
        nested_string(&new_json, &["layout", "split_direction"]),
        "Horizontal"
    );
}

#[test]
fn test_migration_0_1_2_to_0_1_3_all_fields_present() {
    let new_json = Migration0_1_2.migrate(json!({
        "theme": "light",
        "selected_preset": "Nord",
        "custom_color_overrides": { "background": { "r": 0, "g": 0, "b": 0 } },
        "font_size": 16.0,
        "font_family": "Arial",
        "split_direction": "Vertical",
        "pane_order": "PreviewFirst"
    }));
    assert_present_theme(&new_json);
    assert_present_font(&new_json);
    assert_present_layout(&new_json);
}

#[test]
fn test_migration_0_1_2_not_object() {
    let old_json = json!("not an object");
    assert_eq!(Migration0_1_2.migrate(old_json.clone()), old_json);
}

fn nested_string<'a>(value: &'a serde_json::Value, path: &[&str]) -> &'a str {
    path.iter()
        .try_fold(value, |current, segment| current.get(segment))
        .and_then(serde_json::Value::as_str)
        .unwrap()
}

fn assert_present_theme(value: &serde_json::Value) {
    assert_eq!(nested_string(value, &["theme", "theme"]), "light");
    assert_eq!(nested_string(value, &["theme", "preset"]), "Nord");
    assert!(
        value
            .pointer("/theme/custom_color_overrides")
            .is_some_and(serde_json::Value::is_object)
    );
}

fn assert_present_font(value: &serde_json::Value) {
    assert_eq!(
        value
            .pointer("/font/size")
            .and_then(serde_json::Value::as_f64)
            .unwrap(),
        16.0
    );
    assert_eq!(nested_string(value, &["font", "family"]), "Arial");
}

fn assert_present_layout(value: &serde_json::Value) {
    assert_eq!(
        nested_string(value, &["layout", "split_direction"]),
        "Vertical"
    );
    assert_eq!(
        nested_string(value, &["layout", "pane_order"]),
        "PreviewFirst"
    );
}
