use super::*;

pub(super) fn wait_for_url_load(app: &mut KatanaApp, ctx: &egui::Context) -> TestResult {
    wait_for_all_url_loads(app, ctx)
}

pub(super) fn wait_for_all_url_loads(app: &mut KatanaApp, ctx: &egui::Context) -> TestResult {
    let deadline = Instant::now() + URL_LOAD_TIMEOUT;
    while app.state.url_tab.is_loading {
        app.poll_url_source(ctx);
        for preview in app.tab_previews.iter_mut() {
            preview.pane.poll_html_browser(ctx);
        }
        if Instant::now() >= deadline {
            return Err("timed out waiting for the HTML URL response".into());
        }
        thread::sleep(Duration::from_millis(5));
    }
    app.poll_url_source(ctx);
    for preview in app.tab_previews.iter_mut() {
        preview.pane.poll_html_browser(ctx);
    }
    if let Some(error) = &app.state.url_tab.last_error {
        return Err(format!("HTML URL load failed: {error}").into());
    }
    Ok(())
}

pub(super) fn wait_for_browser_frame(
    app: &mut KatanaApp,
    ctx: &egui::Context,
) -> TestResult<(f32, f32)> {
    start_pending_browser_sessions(app)?;
    app.wait_for_html_browser_frame_for_test(ctx, BROWSER_UPDATE_TIMEOUT)?;
    assert!(app.html_browser_frame_generation_for_test().is_some());
    app.html_browser_frame_viewport_for_test()
        .ok_or_else(|| "HTML browser update did not contain a frame".into())
}

pub(super) fn active_preview_session_generation(app: &KatanaApp) -> TestResult<u64> {
    let active_path = app
        .state
        .active_path()
        .ok_or("active document is missing")?;
    app.tab_previews
        .iter()
        .find(|preview| preview.path == active_path)
        .map(|preview| preview.pane.session_generation)
        .ok_or_else(|| "active preview is missing".into())
}

pub(super) fn wait_for_preview_reload(
    app: &mut KatanaApp,
    ctx: &egui::Context,
    previous_session_generation: u64,
    expected_rgb: [u8; 3],
) -> TestResult<u64> {
    let deadline = Instant::now() + BROWSER_UPDATE_TIMEOUT;
    loop {
        for preview in app.tab_previews.iter_mut() {
            preview.pane.poll_html_browser(ctx);
        }
        let session_generation = active_preview_session_generation(app)?;
        if session_generation != previous_session_generation
            && app
                .html_browser_frame_matching_rgb_pixels_for_test(expected_rgb)
                .is_some_and(|pixels| pixels > 0)
        {
            return Ok(session_generation);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "timed out waiting for preview reload from session {previous_session_generation}"
            )
            .into());
        }
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn start_pending_browser_sessions(app: &mut KatanaApp) -> TestResult {
    let viewport =
        katana_document_viewer::browser_session::HtmlBrowserViewport::new(1024, 768, 1.0)?;
    for preview in app.tab_previews.iter_mut() {
        preview.pane.start_html_browser_for_test(viewport);
    }
    Ok(())
}

pub(super) fn wait_for_logged_requests(
    timeout: Duration,
    request_log: &std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    required: &[&str],
) -> TestResult {
    let deadline = Instant::now() + timeout;
    loop {
        {
            let requests = request_log.lock().map_err(|error| error.to_string())?;
            if required
                .iter()
                .all(|path| requests.iter().any(|entry| entry == path))
            {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "timed out waiting for browser resource requests: {:?}",
                *request_log.lock().map_err(|error| error.to_string())?
            )
            .into());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

pub(super) fn assert_browser_document(
    app: &KatanaApp,
    url: &str,
) -> TestResult<std::path::PathBuf> {
    let path = app
        .state
        .active_path()
        .ok_or("HTML URL did not become the active document")?;
    let source = app
        .state
        .url_tab
        .source_for_document(&path)
        .ok_or("active HTML URL source is missing")?;
    let pane = &app
        .tab_previews
        .iter()
        .find(|preview| preview.path == path)
        .ok_or("active HTML URL preview is missing")?
        .pane;

    assert_eq!(source.raw_html, HTML);
    assert_eq!(source.origin, url);
    assert!(pane.has_html_browser());
    assert!(pane.sections.is_empty());
    Ok(path)
}
