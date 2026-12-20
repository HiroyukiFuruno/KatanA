use super::*;

#[test]
fn user_entered_file_url_opens_the_local_html_browser_session() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let directory = tempfile::tempdir()?;
    let (url, canonical_path, canonical_url) = local_document(directory.path())?;
    let ctx = egui::Context::default();
    let mut app = app();
    app.state.workspace.data = Some(katana_core::workspace::Workspace::new(
        directory.path(),
        Vec::new(),
    ));
    queue_stale_response(&mut app)?;

    app.handle_open_url(&ctx, "ftp://example.test/index.html".to_string());
    app.handle_open_url(&ctx, url.to_string());
    app.poll_url_source(&ctx);
    let viewport = wait_for_browser_frame(&mut app, &ctx)?;
    assert_local_source(&app, &canonical_path, &canonical_url);
    assert!(viewport.0 > 0.0 && viewport.1 > 0.0);
    assert!(app.state.url_tab.pending_url_requests.is_empty());
    assert_eq!(app.state.url_tab.tabs.len(), 1);
    assert!(!app.state.url_tab.is_loading);
    assert_eq!(app.state.layout.status_message, None);
    Ok(())
}

fn local_document(
    directory: &std::path::Path,
) -> TestResult<(url::Url, std::path::PathBuf, url::Url)> {
    let path = directory.join("local document.html");
    std::fs::write(
        &path,
        "<html><body style=\"background:#123456\"><p>Local document</p></body></html>",
    )?;
    let mut url = url::Url::from_file_path(&path).map_err(|_| "file URL")?;
    url.set_query(Some("slide=2"));
    url.set_fragment(Some("deck"));
    let canonical_path = path.canonicalize()?;
    let mut canonical_url =
        url::Url::from_file_path(&canonical_path).map_err(|_| "canonical file URL")?;
    canonical_url.set_query(url.query());
    canonical_url.set_fragment(url.fragment());
    Ok((url, canonical_path, canonical_url))
}
fn queue_stale_response(app: &mut KatanaApp) -> TestResult {
    let (sender, pending_request) = pending_url_request(
        "https://example.test/stale.html",
        None,
        Instant::now() + URL_SOURCE_TIMEOUT,
    );
    sender.send(Ok(crate::state::FetchedUrlSource::Html(
        crate::state::HtmlSource {
            raw_html: "<p>stale remote response</p>".to_string(),
            source_url: "https://example.test/stale.html".to_string(),
            origin: "https://example.test/stale.html".to_string(),
        },
    )))?;
    app.state
        .url_tab
        .pending_url_requests
        .push_back(pending_request);
    app.state.url_tab.is_loading = true;
    Ok(())
}
fn assert_local_source(
    app: &KatanaApp,
    canonical_path: &std::path::Path,
    canonical_url: &url::Url,
) {
    assert_eq!(app.state.active_path().as_deref(), Some(canonical_path));
    assert_eq!(app.state.url_tab.input, canonical_url.as_str());
    assert_eq!(app.state.url_tab.last_error, None);
    assert_eq!(
        app.html_browser_origin_for_test().as_deref(),
        Some(canonical_url.as_str())
    );
    assert_eq!(
        app.state
            .url_tab
            .source_for_document(canonical_path)
            .map(|source| source.origin.as_str()),
        Some(canonical_url.as_str())
    );
}
