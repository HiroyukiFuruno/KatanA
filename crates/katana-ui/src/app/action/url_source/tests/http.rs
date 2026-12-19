use super::*;

#[test]
fn user_entered_http_document_keeps_origin_through_refresh_and_browser_session() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let (url, server) = html_server()?;
    let ctx = egui::Context::default();
    let mut app = app();

    app.handle_open_url(&ctx, url.clone());
    wait_for_url_load(&mut app, &ctx)?;
    let path = assert_browser_document(&app, &url)?;
    let viewport = wait_for_browser_frame(&mut app, &ctx)?;
    assert!(viewport.0 > 0.0 && viewport.1 > 0.0);

    app.handle_action_refresh_document(&ctx, true);
    wait_for_url_load(&mut app, &ctx)?;
    assert_eq!(assert_browser_document(&app, &url)?, path);
    server.join().map_err(|_| "HTML server panicked")??;
    Ok(())
}

#[test]
fn response_uses_final_redirect_url_as_origin() -> TestResult {
    let request = ValidatedHttpUrl::parse("https://example.test/start").expect("request url");
    let response = ehttp::Response {
        url: "https://example.test/final.html".to_string(),
        ok: true,
        status: 200,
        status_text: "status".to_string(),
        headers: ehttp::Headers::new(&[("content-type", "text/html; charset=utf-8")]),
        bytes: b"<html></html>".to_vec(),
    };

    let source = request
        .process_response(Ok(response))
        .expect("process response");
    let crate::state::FetchedUrlSource::Html(source) = source else {
        return Err("expected HTML source".into());
    };

    assert_eq!(source.origin, "https://example.test/final.html");
    assert_eq!(source.source_url, "https://example.test/final.html");
    Ok(())
}

#[test]
fn loopback_html_redirect_sets_origin_to_final_url() -> TestResult {
    let (url, request_log, server) = html_server_with_redirect()?;
    let final_url = format!("{url}/final");
    let ctx = egui::Context::default();
    let mut app = app();

    app.handle_open_url(&ctx, format!("{url}/start"));
    wait_for_all_url_loads(&mut app, &ctx)?;

    let active = app.state.active_path().ok_or("no active path")?;
    let source = app
        .state
        .url_tab
        .source_for_document(&active)
        .ok_or("source missing")?;
    assert_eq!(source.origin, final_url);
    assert_eq!(source.source_url, final_url);

    wait_for_logged_requests(
        std::time::Duration::from_secs(2),
        &request_log,
        &["/start", "/final"],
    )?;

    server.join().map_err(|_| "redirect server panicked")??;
    Ok(())
}

#[test]
fn remote_document_path_is_stable_and_isolated_from_local_files() {
    let first = remote_document_path("https://example.com/docs", "html");
    let second = remote_document_path("https://example.com/docs", "html");

    assert_eq!(first, second);
    assert!(first.to_string_lossy().starts_with("Katana://URL/"));
    assert_eq!(
        first.extension().and_then(|extension| extension.to_str()),
        Some("html")
    );
}

#[test]
fn failed_document_identity_preserves_local_paths_and_isolates_remote_urls() -> TestResult {
    let directory = tempfile::tempdir()?;
    let local = directory.path().join("missing report.PDF");
    let local_url = url::Url::from_file_path(&local).map_err(|_| "local URL")?;
    let (local_format, local_path) =
        failed_document_identity(local_url.as_str()).ok_or("local identity")?;
    assert_eq!(
        local_format,
        katana_core::document_source::BinaryDocumentFormat::Pdf
    );
    assert_eq!(local_path, local);

    let (remote_format, remote_path) =
        failed_document_identity("https://example.test/deck.pptx?download=1")
            .ok_or("remote identity")?;
    assert_eq!(
        remote_format,
        katana_core::document_source::BinaryDocumentFormat::Pptx
    );
    assert!(remote_path.to_string_lossy().starts_with("Katana://URL/"));
    assert_eq!(
        remote_path.extension().and_then(|value| value.to_str()),
        Some("pptx")
    );
    assert!(failed_document_identity("https://example.test/page.html").is_none());
    Ok(())
}
