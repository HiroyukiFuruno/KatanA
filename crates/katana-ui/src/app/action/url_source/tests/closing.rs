use super::*;

#[test]
fn closing_target_document_cancels_its_pending_url_request() -> TestResult {
    use crate::app::action::ActionOps;
    use katana_core::document::Document;

    let ctx = egui::Context::default();
    let mut app = app();
    let target = std::path::PathBuf::from("target.md");
    app.state
        .document
        .open_documents
        .push(Document::new(target.clone(), "original"));
    app.state.document.active_doc_idx = Some(0);
    let (_sender, pending_request) = pending_url_request(
        "https://example.test/target.html",
        Some(target),
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.state.url_tab.is_loading = true;

    app.process_action(&ctx, AppAction::ForceCloseDocument(0));

    assert!(app.state.document.open_documents.is_empty());
    assert!(app.state.url_tab.pending_url_requests.is_empty());
    assert!(!app.state.url_tab.is_loading);
    Ok(())
}

#[test]
fn closing_target_preserves_user_entered_pending_url_request() -> TestResult {
    let ctx = egui::Context::default();
    let mut app = with_pending_target_and_user_request();

    app.process_action(&ctx, AppAction::CloseDocument(0));
    assert!(app.state.layout.pending_close_confirm.is_some());
    assert_eq!(app.state.url_tab.pending_url_requests.len(), 2);
    app.state.document.open_documents[0].is_dirty = false;
    app.state.document.open_documents[0].is_pinned = true;
    app.cleanup_closed_tab_previews();
    assert_eq!(app.state.url_tab.pending_url_requests.len(), 2);
    app.state.document.open_documents[0].is_pinned = false;
    app.process_action(&ctx, AppAction::ForceCloseDocument(0));

    assert_eq!(app.state.url_tab.pending_url_requests.len(), 1);
    assert!(
        app.state.url_tab.pending_url_requests[0]
            .target_document
            .is_none()
    );
    Ok(())
}

fn with_pending_target_and_user_request() -> KatanaApp {
    use katana_core::document::Document;

    let mut app = app();
    let target = std::path::PathBuf::from("target.md");
    app.state
        .document
        .open_documents
        .push(Document::new(target.clone(), "original"));
    app.state.document.open_documents[0].is_dirty = true;
    app.state.document.active_doc_idx = Some(0);
    for target_document in [Some(target), None] {
        let (_sender, pending_request) = pending_url_request(
            "https://example.test/pending.html",
            target_document,
            Instant::now() + URL_SOURCE_TIMEOUT,
        );
        app.state
            .url_tab
            .pending_url_requests
            .push_back(pending_request);
    }
    app.state.url_tab.is_loading = true;
    app
}
#[test]
fn completed_request_cannot_reopen_closed_target_or_replace_new_generation() {
    let ctx = egui::Context::default();
    let mut app = app();
    reopen_target_before_delivery(&mut app, &ctx);
    enqueue_closed_target_error(&mut app);
    let (_timeout_sender, timeout_request) = pending_url_request(
        "https://example.test/closed-timeout.pdf",
        Some(std::path::PathBuf::from("closed-timeout.html")),
        Instant::now(),
    );
    app.state
        .url_tab
        .pending_url_requests
        .push_back(timeout_request);

    app.poll_url_source(&ctx);

    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "new generation"
    );
    assert!(app.state.url_tab.last_error.is_none());
    assert!(app.state.layout.status_message.is_none());
}

fn reopen_target_before_delivery(app: &mut KatanaApp, ctx: &egui::Context) {
    use katana_core::document::Document;

    let target = std::path::PathBuf::from("target.html");
    app.state
        .document
        .open_documents
        .push(Document::new(target.clone(), "old generation"));
    app.state.document.active_doc_idx = Some(0);
    let (sender, pending_request) = pending_url_request(
        "https://example.test/old.html",
        Some(target.clone()),
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.state.url_tab.is_loading = true;
    app.process_action(ctx, AppAction::ForceCloseDocument(0));
    app.state
        .document
        .open_documents
        .push(Document::new(target.clone(), "new generation"));
    app.state.document.active_doc_idx = Some(0);
    let _ = sender.send(Ok(crate::state::FetchedUrlSource::Html(
        crate::state::HtmlSource {
            raw_html: "<html><body>old generation</body></html>".to_string(),
            source_url: "https://example.test/old.html".to_string(),
            origin: "https://example.test/old.html".to_string(),
        },
    )));
}
fn enqueue_closed_target_error(app: &mut KatanaApp) {
    let (error_sender, error_request) = pending_url_request(
        "https://example.test/closed-error.pdf",
        Some(std::path::PathBuf::from("closed-error.html")),
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    let _ = error_sender.send(Err(crate::state::HtmlSourceError::Timeout {
        url: "https://example.test/closed-error.pdf".to_string(),
        seconds: URL_SOURCE_TIMEOUT.as_secs(),
    }));
    app.state
        .url_tab
        .pending_url_requests
        .push_back(error_request);
}
