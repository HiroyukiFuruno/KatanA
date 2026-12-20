use super::*;

#[test]
fn invalid_url_and_disconnected_request_are_visible_as_status_errors() {
    let ctx = egui::Context::default();
    let mut app = app();

    app.handle_open_url(&ctx, "ftp://example.com/index.html".to_string());
    assert!(matches!(
        app.state.url_tab.last_error,
        Some(crate::state::HtmlSourceError::InvalidUrl(_))
    ));
    assert!(matches!(
        app.state.layout.status_message,
        Some((_, crate::app_state::StatusType::Error))
    ));

    let (sender, pending_request) = pending_url_request(
        "https://example.test/disconnected.pdf",
        None,
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    drop(sender);
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.poll_url_source(&ctx);
    assert!(matches!(
        app.state.url_tab.last_error,
        Some(crate::state::HtmlSourceError::Network(_))
    ));
}

#[test]
fn expired_document_request_reports_source_url_and_recovers_loading_state() {
    let ctx = egui::Context::default();
    let mut app = app();
    let source_url = "https://example.test/slow.pdf";
    let (_sender, pending_request) = pending_url_request(source_url, None, Instant::now());
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.state.url_tab.input = source_url.to_string();
    app.state.url_tab.is_loading = true;

    app.poll_url_source(&ctx);

    assert_eq!(
        app.state.url_tab.last_error,
        Some(crate::state::HtmlSourceError::Timeout {
            url: source_url.to_string(),
            seconds: URL_SOURCE_TIMEOUT.as_secs(),
        })
    );
    assert!(app.state.url_tab.pending_url_requests.is_empty());
    assert!(!app.state.url_tab.is_loading);
    let details = app.document_failure_for_test().expect("document failure");
    assert!(details.contains("Layer: source intake"));
    assert!(details.contains("Operation: fetch"));
    assert!(details.contains("Format: pdf"));
    assert!(details.contains(source_url));
    assert!(details.contains("timed out after 30 seconds"));
}

#[test]
fn completed_request_for_closed_target_is_discarded() {
    let ctx = egui::Context::default();
    let mut app = app();
    let target = std::path::PathBuf::from("closed.html");
    let (sender, pending_request) = pending_url_request(
        "https://example.test/closed.html",
        Some(target),
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.state.url_tab.is_loading = true;
    let _ = sender.send(Ok(crate::state::FetchedUrlSource::Html(
        crate::state::HtmlSource {
            raw_html: "<html><body>stale</body></html>".to_string(),
            source_url: "https://example.test/closed.html".to_string(),
            origin: "https://example.test/closed.html".to_string(),
        },
    )));

    app.poll_url_source(&ctx);

    assert!(app.state.document.open_documents.is_empty());
    assert!(app.state.url_tab.tabs.is_empty());
    assert!(!app.state.url_tab.is_loading);
}

#[test]
fn failed_document_url_opens_structured_source_intake_diagnostics() -> TestResult {
    let directory = tempfile::tempdir()?;
    let missing = directory.path().join("missing.pdf");
    let url = url::Url::from_file_path(&missing).map_err(|_| "file URL")?;
    let ctx = egui::Context::default();
    let mut app = app();

    app.handle_open_url(&ctx, url.to_string());

    let details = app.document_failure_for_test().ok_or("document failure")?;
    assert!(details.contains("Layer: source intake"));
    assert!(details.contains("Operation: fetch"));
    assert!(details.contains("Format: pdf"));
    assert!(details.contains("missing.pdf"));
    assert!(details.contains("Cause: Local file error"));
    assert_eq!(
        app.state.active_view_mode(),
        crate::state::document::ViewMode::PreviewOnly
    );
    Ok(())
}
