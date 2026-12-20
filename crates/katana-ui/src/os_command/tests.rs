use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn test_os_command_ops_get() {
    /* WHY: verify it doesn't return the raw key for a known command */
    let result = OsCommandOps::get("save_document");
    assert_ne!(result, "save_document");

    /* WHY: Unkown key returns the key itself */
    let missing = OsCommandOps::get("missing_key_123");
    assert_eq!(missing, "missing_key_123");
}

#[test]
fn test_replace_in_text() {
    let result = OsCommandOps::replace_in_text("Press {{os_cmd:save_document}} to save.");
    assert!(!result.contains("{{os_cmd:save_document}}"));
    assert!(result.starts_with("Press "));
    assert!(result.ends_with(" to save."));
}

#[test]
fn test_render_shortcut_row() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(400.0, 300.0))
        .build_ui(|ui| {
            OsCommandOps::render_shortcut_row(ui, "Label: {{os_cmd:save_document}}");
            OsCommandOps::render_shortcut_row(ui, "Missing {{os_cmd:unknown_123}}");
            OsCommandOps::render_shortcut_row(ui, "No OS Cmd");
            OsCommandOps::render_shortcut_row(ui, "Empty shortcut: {{os_cmd:}}");
        });
    harness.run();
}

#[test]
fn shortcut_row_places_key_after_label() {
    let mut harness = egui_kittest::Harness::builder().build_ui(|ui| {
        OsCommandOps::render_shortcut_row(ui, "Label {{os_cmd:unknown_123}}");
    });
    harness.run();
    let label = harness.get_by_label("Label").rect();
    let key = harness.get_by_label("UNKNOWN_123").rect();
    assert!(key.left() > label.right());
}

#[test]
fn test_render() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(400.0, 300.0))
        .build_ui(|ui| {
            OsCommandOps::render_mixed(ui, "Press {{os_cmd:save_document}} to save.");
            OsCommandOps::render_mixed(ui, "Missing {{os_cmd:unknown}}.");
            OsCommandOps::render_mixed(ui, "No shortcut here.");
            OsCommandOps::render_mixed(ui, "Empty {{os_cmd:}}");
            OsCommandOps::render_mixed(ui, "{{os_cmd:just_shortcut}}");
            OsCommandOps::render_mixed(ui, "Unclosed {{os_cmd:unclosed_template");
        });
    harness.run();
}
