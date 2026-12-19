use super::preserve_html_preview_session;
use crate::preview_pane::PreviewPane;
use crate::shell::KatanaApp;
use crate::shell::TabPreviewCache;
use crate::state::HtmlSource;
use std::sync::Arc;
mod dirty_target;
mod queue;
mod reused_target;

#[test]
fn top_level_navigation_moves_the_existing_browser_session_to_the_target_path() {
    let previous = std::path::PathBuf::from("workspace/index.html");
    let target = std::path::PathBuf::from("workspace/linked.html");
    let mut previews = vec![preview(previous.clone()), preview(target.clone())];

    preserve_html_preview_session(&mut previews, &previous, &target);

    assert_eq!(previews.len(), 1);
    assert_eq!(previews[0].path, target);
}

#[test]
fn document_navigation_preserves_one_browser_surface_and_its_tab_history() {
    let mut app = test_app();
    let initial_path = std::path::PathBuf::from("Katana://URL/initial.html");
    let target_path = std::path::PathBuf::from("Katana://URL/target.html");
    app.replace_html_document(
        source("https://example.com/initial"),
        initial_path.clone(),
        None,
    );

    app.replace_html_document(
        source("https://example.com/target"),
        target_path.clone(),
        Some(initial_path),
    );

    assert_eq!(app.tab_previews.len(), 1);
    assert_eq!(app.tab_previews[0].path, target_path);
    assert_eq!(
        app.html_browser_navigation_history_for_test(),
        Some(vec![
            "https://example.com/initial".to_owned(),
            "https://example.com/target".to_owned(),
        ])
    );
}

#[test]
fn same_path_reload_replaces_document_and_updates_browser_history() {
    let mut app = test_app();
    let path = std::path::PathBuf::from("Katana://URL/reload.html");
    app.replace_html_document(
        source_with_body("https://example.com/first", "first"),
        path.clone(),
        None,
    );
    app.replace_html_document(
        source_with_body("https://example.com/second", "second"),
        path.clone(),
        Some(path.clone()),
    );

    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "<html><body>second</body></html>"
    );
    assert_eq!(app.state.active_path(), Some(path));
    assert_eq!(
        app.html_browser_navigation_history_for_test(),
        Some(vec![
            "https://example.com/first".to_owned(),
            "https://example.com/second".to_owned(),
        ])
    );
}

#[test]
fn invalid_browser_origin_keeps_existing_document_and_preview() {
    let mut app = test_app();
    let path = std::path::PathBuf::from("Katana://URL/invalid-origin.html");
    app.replace_html_document(source("https://example.com/valid"), path.clone(), None);
    let document_before = app.state.document.open_documents[0].clone();
    let history_before = app
        .html_browser_navigation_history_for_test()
        .expect("existing preview history");

    app.replace_html_document(
        HtmlSource {
            raw_html: "<html><body>invalid</body></html>".to_owned(),
            source_url: "not-a-url".to_owned(),
            origin: "not-a-url".to_owned(),
        },
        path.clone(),
        Some(path.clone()),
    );

    assert_eq!(app.state.document.open_documents[0], document_before);
    assert_eq!(app.state.active_path(), Some(path));
    assert_eq!(
        app.html_browser_navigation_history_for_test(),
        Some(history_before)
    );
}

fn preview(path: std::path::PathBuf) -> TabPreviewCache {
    TabPreviewCache {
        path,
        pane: PreviewPane::default(),
        hash: 0,
    }
}

fn source(url: &str) -> HtmlSource {
    source_with_body(url, "browser")
}

fn source_with_body(url: &str, body: &str) -> HtmlSource {
    HtmlSource {
        raw_html: format!("<html><body>{body}</body></html>"),
        source_url: url.to_owned(),
        origin: url.to_owned(),
    }
}

fn test_app() -> KatanaApp {
    let state = crate::app_state::AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn file_navigation_to_an_open_dirty_target_preserves_target_state() -> TestResult {
    use dirty_target::*;
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();

    let temporary_directory = tempfile::tempdir()?;
    let (source_path, target_path) = write_documents(temporary_directory.path())?;
    let (mut app, target_url) = open_dirty_target(&source_path, &target_path)?;
    let target_history = preview_history(&app, &target_path);
    let mut target_navigation_url = target_url.clone();
    target_navigation_url.set_fragment(Some("details"));
    app.handle_html_navigation(
        &egui::Context::default(),
        source_path.to_path_buf(),
        target_navigation_url.to_string(),
    );

    assert_dirty_buffers(&app, &target_path);
    assert_preview_history(
        &app,
        &source_path,
        &target_path,
        target_history,
        &target_navigation_url,
    );
    assert_dirty_render(&mut app, &target_path, &target_navigation_url)
}
