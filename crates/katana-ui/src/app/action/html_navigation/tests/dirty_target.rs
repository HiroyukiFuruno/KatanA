use super::{KatanaApp, TestResult, source_with_body, test_app};
use katana_platform::{PaneOrder, SplitDirection};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
pub(super) fn preview_history(app: &KatanaApp, target_path: &Path) -> Vec<String> {
    app.tab_previews
        .iter()
        .find(|preview| preview.path == target_path)
        .and_then(|preview| preview.pane.html_browser_navigation_history())
        .expect("target preview history")
}
pub(super) fn assert_dirty_render(
    app: &mut KatanaApp,
    target_path: &Path,
    target_navigation_url: &url::Url,
) -> TestResult {
    show_target(app, target_path, target_navigation_url)?;
    assert!(
        app.html_browser_frame_matching_rgb_pixels_for_test([255, 0, 0])
            .is_some_and(|pixels| pixels > 0),
        "dirty target preview must render the preserved buffer"
    );
    assert_eq!(
        app.html_browser_origin_for_test(),
        Some(target_navigation_url.to_string())
    );
    Ok(())
}

pub(super) fn write_documents(directory: &Path) -> TestResult<(PathBuf, PathBuf)> {
    let source_path = directory.join("source.html");
    let target_path = directory.join("target.html");
    std::fs::write(&source_path, "<html><body>source-file</body></html>")?;
    std::fs::write(
        &target_path,
        "<html><body style=\"background: rgb(0, 0, 255)\">target-file</body></html>",
    )?;

    Ok((source_path, target_path))
}
pub(super) fn open_dirty_target(
    source_path: &Path,
    target_path: &Path,
) -> TestResult<(KatanaApp, url::Url)> {
    let mut app = test_app();
    let source_url = url::Url::from_file_path(source_path).map_err(|()| "source URL")?;
    let target_url = url::Url::from_file_path(target_path).map_err(|()| "target URL")?;
    let source_document = source_with_body(source_url.as_str(), "source-document");
    let target_document = source_with_body(target_url.as_str(), "target-document");
    app.replace_html_document(source_document, source_path.to_path_buf(), None);
    app.replace_html_document(target_document, target_path.to_path_buf(), None);
    app.state.document.open_documents[1].update_buffer(
        "<html><body style=\"background: rgb(255, 0, 0)\">unsaved-target</body></html>",
    );
    app.state.document.open_documents[1].is_pinned = true;
    app.state
        .set_active_view_mode(crate::state::ViewMode::Split);
    app.state
        .set_active_split_direction(SplitDirection::Vertical);
    app.state.set_active_pane_order(PaneOrder::PreviewFirst);
    app.state.document.active_doc_idx = Some(0);
    Ok((app, target_url))
}
pub(super) fn assert_dirty_buffers(app: &KatanaApp, target_path: &Path) {
    assert_eq!(app.state.document.open_documents.len(), 2);
    assert_eq!(app.state.active_path(), Some(target_path.to_path_buf()));
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "<html><body>source-document</body></html>"
    );
    assert_eq!(
        app.state.document.open_documents[1].buffer,
        "<html><body style=\"background: rgb(255, 0, 0)\">unsaved-target</body></html>"
    );
    assert!(app.state.document.open_documents[1].is_dirty);
    assert!(app.state.document.open_documents[1].is_pinned);
    assert_eq!(app.state.active_split_direction(), SplitDirection::Vertical);
    assert_eq!(app.state.active_pane_order(), PaneOrder::PreviewFirst);
}
pub(super) fn assert_preview_history(
    app: &KatanaApp,
    source_path: &Path,
    target_path: &Path,
    target_history: Vec<String>,
    target_navigation_url: &url::Url,
) {
    assert_eq!(
        app.tab_previews
            .iter()
            .filter(|preview| preview.path == source_path || preview.path == target_path)
            .count(),
        2
    );
    assert_eq!(
        app.tab_previews
            .iter()
            .find(|preview| preview.path == target_path)
            .and_then(|preview| preview.pane.html_browser_navigation_history()),
        Some({
            let mut history = target_history;
            history.push(target_navigation_url.to_string());
            history
        })
    );
}
fn show_target(
    app: &mut KatanaApp,
    target_path: &Path,
    target_navigation_url: &url::Url,
) -> TestResult {
    let viewport =
        katana_document_viewer::browser_session::HtmlBrowserViewport::new(320, 240, 1.0)?;
    let startup_started = Instant::now();
    let startup_accepted = app
        .tab_previews
        .iter_mut()
        .find(|preview| preview.path == target_path)
        .ok_or("target preview missing")?
        .pane
        .start_html_browser_for_test(viewport);
    app.wait_for_html_browser_frame_for_test(&egui::Context::default(), Duration::from_secs(2))
        .map_err(|error| {
            startup_failure(
                app,
                startup_started,
                startup_accepted,
                &error,
                target_navigation_url,
            )
        })?;
    Ok(())
}
fn startup_failure(
    app: &KatanaApp,
    startup_started: Instant,
    startup_accepted: bool,
    error: &str,
    target_navigation_url: &url::Url,
) -> String {
    let original_error = format!(
        "{error}; startup_accepted={startup_accepted}; elapsed_ms={}; idle={:?}; generation={:?}; origin_matches={}; resources={:?}",
        startup_started.elapsed().as_millis(),
        app.html_browser_is_idle_for_test(),
        app.html_browser_frame_generation_for_test(),
        app.html_browser_origin_for_test().as_deref() == Some(target_navigation_url.as_str()),
        app.preview_resource_counts_for_test(),
    );
    #[cfg(target_os = "macos")]
    if let Some(sample) = super::super::diagnostics::capture_if_enabled() {
        return match sample {
            Ok(path) => format!("{original_error}; sample={}", path.display()),
            Err(error) => format!("{original_error}; sample_error={error}"),
        };
    }
    original_error
}
