use super::diff_review_test_support::{document_fixture, make_app};
use crate::app::{ActionOps, DocumentOps};
use crate::app_action::AppAction;

const FIRST_WORD_END: usize = 5;
const HTML_TEXT_START: usize = 4;
const HTML_TEXT_END: usize = 10;
const BETA_END: usize = 4;

#[test]
fn replace_text_updates_buffer_and_open_document_search_matches() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha alpha\n");
    app.handle_select_document(path, true);
    app.state.search.doc_search_open = true;
    app.state.search.doc_search.query = "beta".to_string();

    app.process_action(
        &ctx,
        AppAction::ReplaceText {
            span: 0..FIRST_WORD_END,
            replacement: "beta".to_string(),
        },
    );

    assert_eq!(app.state.active_document().unwrap().buffer, "beta alpha\n");
    assert_eq!(app.state.search.doc_search_matches, vec![0..BETA_END]);
}

#[test]
fn replace_text_does_not_queue_html_preview_before_save() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.html");
    std::fs::write(&path, "<h1>Before</h1>").unwrap();
    app.handle_select_document(path, true);

    app.process_action(
        &ctx,
        AppAction::ReplaceText {
            span: HTML_TEXT_START..HTML_TEXT_END,
            replacement: "After".to_string(),
        },
    );

    assert_eq!(
        app.state.active_document().unwrap().buffer,
        "<h1>After</h1>"
    );
    assert!(app.pending_html_preview_refresh.is_none());
}

#[test]
fn replace_text_no_op_leaves_buffer_update_time_unchanged() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");
    app.handle_select_document(path, true);

    app.process_action(
        &ctx,
        AppAction::ReplaceText {
            span: 0..FIRST_WORD_END,
            replacement: "alpha".to_string(),
        },
    );

    assert_eq!(app.state.active_document().unwrap().buffer, "alpha\n");
    assert!(app.state.diagnostics.last_buffer_update.is_none());
}
