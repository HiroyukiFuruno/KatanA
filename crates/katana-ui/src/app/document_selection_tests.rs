use super::diff_review_test_support::{document_fixture, make_app};
use crate::app::DocumentOps;

#[test]
fn selecting_new_document_activates_and_loads_content() {
    let mut app = make_app();
    let (_dir, path) = document_fixture("# Title\n");

    app.handle_select_document(path.clone(), true);

    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.active_document().unwrap().path, path);
    assert_eq!(app.state.active_document().unwrap().buffer, "# Title\n");
}

#[test]
fn background_selection_keeps_active_document_empty_and_unloaded() {
    let mut app = make_app();
    let (_dir, path) = document_fixture("# Background\n");

    app.handle_select_document(path.clone(), false);

    assert_eq!(app.state.document.active_doc_idx, None);
    let document = &app.state.document.open_documents[0];
    assert_eq!(document.path, path);
    assert!(!document.is_loaded);
    assert!(document.buffer.is_empty());
}

#[test]
fn selecting_existing_unloaded_document_reloads_its_content() {
    let mut app = make_app();
    let (_dir, path) = document_fixture("# Reloaded\n");
    app.handle_select_document(path.clone(), false);

    app.handle_select_document(path, true);

    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.active_document().unwrap().buffer, "# Reloaded\n");
    assert!(app.state.active_document().unwrap().is_loaded);
}

#[test]
fn selecting_unreadable_document_reports_open_error() {
    let mut app = make_app();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("not-a-document");
    std::fs::create_dir(&path).unwrap();

    app.handle_select_document(path, true);

    assert!(app.state.document.open_documents.is_empty());
    assert!(app.state.layout.status_message.is_some());
}
