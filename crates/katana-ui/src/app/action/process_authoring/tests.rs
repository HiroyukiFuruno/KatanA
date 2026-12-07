use super::KatanaApp;
use crate::app_action::MarkdownAuthoringOp;
use crate::app_state::AppState;
use eframe::egui::text::{CCursor, CCursorRange};
use katana_core::document::Document;
use std::path::PathBuf;
use std::sync::Arc;

fn app_with_document(source: &str, is_reference: bool) -> KatanaApp {
    let state = AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    let mut app = KatanaApp::new(state);
    let mut document = Document::new(PathBuf::from("/authoring.md"), source);
    document.is_reference = is_reference;
    app.state.document.open_documents.push(document);
    app.state.document.active_doc_idx = Some(0);
    app
}

#[test]
fn raw_insert_replaces_reverse_non_ascii_selection_and_updates_cursor() {
    let mut app = app_with_document("\u{3042}\u{3044}\u{3046}\u{3048}\u{304a}", false);
    app.editor_cursor_range = Some(CCursorRange {
        primary: CCursor::new(1),
        secondary: CCursor::new(4),
        h_pos: None,
    });

    app.handle_action_insert_raw_markdown("RAW");

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "\u{3042}RAW\u{304a}"
    );
    assert_eq!(app.pending_editor_cursor, Some((4, 4)));
}

#[test]
fn markdown_format_replaces_reverse_non_ascii_selection_and_updates_cursor() {
    let mut app = app_with_document("\u{3042}\u{3044}\u{3046}\u{3048}\u{304a}", false);
    app.editor_cursor_range = Some(CCursorRange {
        primary: CCursor::new(1),
        secondary: CCursor::new(4),
        h_pos: None,
    });

    app.handle_action_author_markdown(MarkdownAuthoringOp::Bold);

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "\u{3042}**\u{3044}\u{3046}\u{3048}**\u{304a}"
    );
    assert_eq!(app.pending_editor_cursor, Some((3, 6)));
}

#[test]
fn raw_insert_without_cursor_appends_at_document_end() {
    let mut app = app_with_document("\u{672b}\u{5c3e}", false);

    app.handle_action_insert_raw_markdown("\u{8ffd}\u{52a0}");

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "\u{672b}\u{5c3e}\u{8ffd}\u{52a0}"
    );
    assert_eq!(app.pending_editor_cursor, Some((4, 4)));
}

#[test]
fn markdown_format_without_cursor_appends_at_document_end() {
    let mut app = app_with_document("\u{672b}\u{5c3e}", false);

    app.handle_action_author_markdown(MarkdownAuthoringOp::Bold);

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "\u{672b}\u{5c3e}**text**"
    );
    assert_eq!(app.pending_editor_cursor, Some((4, 8)));
}

#[test]
fn authoring_handlers_are_noop_for_reference_documents() {
    let mut app = app_with_document("\u{53c2}\u{7167}\u{6587}\u{66f8}", true);
    app.editor_cursor_range = Some(CCursorRange::one(CCursor::new(1)));

    app.handle_action_insert_raw_markdown("RAW");
    app.handle_action_author_markdown(MarkdownAuthoringOp::Bold);

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "\u{53c2}\u{7167}\u{6587}\u{66f8}"
    );
    assert_eq!(app.pending_editor_cursor, None);
}
