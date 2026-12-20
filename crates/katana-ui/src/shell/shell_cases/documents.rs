use super::*;

#[test]
fn handle_select_document_image_opens_image_only_reference_tab() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("example.png");
    std::fs::write(&path, [137, 80, 78, 71]).unwrap();

    app.handle_select_document(path.clone(), true);

    let doc = app.state.active_document().unwrap();
    assert_eq!(doc.path, path);
    assert!(doc.is_reference);
    assert!(doc.buffer.starts_with("![](file://"));
    assert_eq!(app.state.active_view_mode(), ViewMode::PreviewOnly);
}

#[test]
fn handle_select_document_switches_to_existing_tab() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");

    app.handle_select_document(path.clone(), true);
    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.document.open_documents.len(), 1);

    app.handle_select_document(path.clone(), true);
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.document.active_doc_idx, Some(0));
}

#[test]
fn handle_update_buffer_without_active_doc_does_nothing() {
    let mut app = make_app();
    app.handle_update_buffer("new content".to_string());
    assert!(app.state.document.open_documents.is_empty());
}

#[test]
fn handle_update_buffer_updates_active_doc_buffer() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path.clone(), true);

    app.handle_update_buffer("# Updated Content".to_string());
    let doc = app.state.active_document().unwrap();
    assert_eq!(doc.buffer, "# Updated Content");
    assert!(doc.is_dirty);
}

#[test]
fn handle_save_document_without_active_doc_does_nothing() {
    let mut app = make_app();
    app.handle_save_document();
    assert!(app.state.layout.status_message.is_none());
}

#[test]
fn test_lazy_loading_flow() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("lazy.md");
    std::fs::write(&path, "# Lazy content").unwrap();

    app.handle_select_document(path.clone(), false);
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert!(!app.state.document.open_documents[0].is_loaded);

    app.handle_select_document(path.clone(), true);
    assert!(app.state.document.open_documents[0].is_loaded);
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "# Lazy content"
    );
}

#[test]
fn handle_save_document_success_sets_status() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path.clone(), true);
    app.handle_update_buffer("# Modified".to_string());

    app.handle_save_document();
    assert!(app.state.layout.status_message.is_some());
}

#[test]
fn html_preview_is_queued_only_after_a_successful_save() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("index.html");
    std::fs::write(&path, "<h1>Before</h1>").unwrap();
    app.handle_select_document(path.clone(), true);

    app.handle_update_buffer("<h1>After</h1>".to_string());
    assert!(app.pending_html_preview_refresh.is_none());

    app.handle_save_document();
    let pending = app
        .pending_html_preview_refresh
        .as_ref()
        .expect("HTML save must queue a deferred preview refresh");
    assert_eq!(pending.path, path);

    let first_due_at = pending.due_at;
    app.handle_update_buffer("<h1>Newest</h1>".to_string());
    app.handle_save_document();

    let coalesced = app
        .pending_html_preview_refresh
        .as_ref()
        .expect("latest HTML save must replace the pending refresh");
    assert_eq!(coalesced.path, path);
    assert!(coalesced.due_at >= first_due_at);
}
