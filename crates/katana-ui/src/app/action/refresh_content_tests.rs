use crate::app_state::{AppState, StatusType};
use crate::shell::KatanaApp as App;
use katana_core::document::{Document, DocumentOps};
use std::sync::Arc;

fn app_with_document(content: &str) -> App {
    let mut app = App::new(AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    ));
    app.state
        .document
        .open_documents
        .push(Document::new("refresh.md", content));
    app
}

#[test]
fn disk_refresh_hash_match_reports_manual_no_change_without_update() {
    let mut app = app_with_document("same");
    app.state.document.open_documents[0].last_imported_disk_hash =
        Some(DocumentOps::compute_hash("same"));

    assert!(!app.apply_disk_refresh_state(0, "same".to_owned(), true));
    assert_eq!(app.state.document.open_documents[0].buffer, "same");
    assert_eq!(
        app.state
            .layout
            .status_message
            .as_ref()
            .map(|(_, kind)| *kind),
        Some(StatusType::Success)
    );
}

#[test]
fn disk_refresh_dirty_warning_is_not_repeated_for_same_hash() {
    let mut app = app_with_document("local");
    app.state.document.open_documents[0].is_dirty = true;

    assert!(!app.apply_disk_refresh_state(0, "disk".to_owned(), false));
    let first_warning = app.state.layout.status_message.clone();
    assert_eq!(
        first_warning.as_ref().map(|(_, kind)| *kind),
        Some(StatusType::Warning)
    );
    assert_eq!(
        app.state.document.open_documents[0].pending_dirty_warning_hash,
        Some(DocumentOps::compute_hash("disk"))
    );

    app.state.layout.status_message = Some(("unchanged".to_owned(), StatusType::Info));
    assert!(!app.apply_disk_refresh_state(0, "disk".to_owned(), false));
    assert_eq!(
        app.state.layout.status_message,
        Some(("unchanged".to_owned(), StatusType::Info))
    );
}

#[test]
fn disk_refresh_clean_document_replaces_content_and_reports_success() {
    let mut app = app_with_document("old");

    assert!(app.apply_disk_refresh_state(0, "new".to_owned(), false));
    let doc = &app.state.document.open_documents[0];
    assert_eq!(doc.buffer, "new");
    assert!(!doc.is_dirty);
    assert_eq!(
        doc.last_imported_disk_hash,
        Some(DocumentOps::compute_hash("new"))
    );
    assert_eq!(
        app.state
            .layout
            .status_message
            .as_ref()
            .map(|(_, kind)| *kind),
        Some(StatusType::Success)
    );
}
