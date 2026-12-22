#[test]
fn successful_refresh_keeps_targeted_request_for_open_document() {
    let directory = tempfile::tempdir().unwrap();
    let workspace_root = directory.path().to_path_buf();
    let document_path = workspace_root.join("open.html");
    std::fs::write(&document_path, "<html>open</html>").unwrap();

    let mut app = make_app();
    app.state.workspace.data = Some(Workspace::new(&workspace_root, Vec::new()));
    app.state
        .document
        .open_documents
        .push(katana_core::document::Document::new(
            document_path.clone(),
            "<html>open</html>".to_string(),
        ));
    app.state.document.active_doc_idx = Some(0);
    let sender = queue_request(
        &mut app,
        Some(document_path),
        "https://example.test/refresh-target.html",
    );
    queued_explorer_result(
        &mut app,
        ExplorerLoadType::Refresh,
        Ok(Workspace::new(&workspace_root, Vec::new())),
        workspace_root,
    );

    let ctx = egui::Context::default();
    app.poll_explorer_load(&ctx);
    assert_eq!(app.state.url_tab.pending_url_requests.len(), 1);
    assert!(app.state.url_tab.is_loading);
    sender
        .send(Err(HtmlSourceError::Network(
            "fixture response".to_string(),
        )))
        .unwrap();
    app.poll_url_source(&ctx);

    assert!(matches!(
        app.state.url_tab.last_error,
        Some(HtmlSourceError::Network(message)) if message == "fixture response"
    ));
    assert!(app.state.url_tab.pending_url_requests.is_empty());
    assert!(!app.state.url_tab.is_loading);
}

#[test]
fn failed_workspace_open_keeps_targeted_request_for_existing_document() {
    let directory = tempfile::tempdir().unwrap();
    let workspace_root = directory.path().to_path_buf();
    let document_path = workspace_root.join("open.html");
    std::fs::write(&document_path, "<html>open</html>").unwrap();

    let mut app = make_app();
    app.state.workspace.data = Some(Workspace::new(&workspace_root, Vec::new()));
    app.state
        .document
        .open_documents
        .push(katana_core::document::Document::new(
            document_path.clone(),
            "<html>open</html>".to_string(),
        ));
    app.state.document.active_doc_idx = Some(0);
    let sender = queue_request(
        &mut app,
        Some(document_path),
        "https://example.test/error-target.html",
    );
    queued_explorer_result(
        &mut app,
        ExplorerLoadType::Open,
        Err(katana_core::workspace::WorkspaceError::NoWorkspace),
        workspace_root,
    );

    let ctx = egui::Context::default();
    app.poll_explorer_load(&ctx);
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.url_tab.pending_url_requests.len(), 1);
    assert!(app.state.url_tab.is_loading);
    sender
        .send(Err(HtmlSourceError::Network(
            "fixture response".to_string(),
        )))
        .unwrap();
    app.poll_url_source(&ctx);

    assert!(matches!(
        app.state.url_tab.last_error,
        Some(HtmlSourceError::Network(message)) if message == "fixture response"
    ));
    assert!(app.state.url_tab.pending_url_requests.is_empty());
    assert!(!app.state.url_tab.is_loading);
}
