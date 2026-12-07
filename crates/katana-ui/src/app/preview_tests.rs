use super::PreviewOps;
use crate::shell::KatanaApp;
use std::sync::Arc;

fn make_app() -> KatanaApp {
    let state = crate::app_state::AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

#[test]
fn refresh_preview_routes_html_file_to_kdv_preview_surface() {
    let mut app = make_app();
    let source = r#"<html><body><h1>Title</h1><p>Body</p></body></html>"#;

    app.refresh_preview(std::path::Path::new("/tmp/index.html"), source);

    let pane = &app.tab_previews[0].pane;
    assert!(pane.has_html_browser());
    assert!(pane.sections.is_empty());
}

#[test]
fn full_refresh_preview_routes_htm_file_to_kdv_preview_surface() {
    let mut app = make_app();
    let source = r#"<details><summary>More</summary><p>Body</p></details>"#;

    app.full_refresh_preview(std::path::Path::new("/tmp/legacy.htm"), source, false, 4);

    let pane = &app.tab_previews[0].pane;
    assert!(pane.has_html_browser());
    assert!(pane.sections.is_empty());
    assert!(pane.render_rx.is_none());
    assert!(!pane.is_loading);
}

#[test]
fn full_refresh_preview_skips_matching_markdown_hash() {
    let mut app = make_app();
    let path = std::path::Path::new("/tmp/repeated.md");
    let source = "# Stable";

    app.full_refresh_preview(path, source, false, 4);
    let first_hash = app.tab_previews[0].hash;
    let first_generation = app.tab_previews[0].pane.session_generation;
    app.full_refresh_preview(path, source, false, 4);

    assert_ne!(first_hash, 0);
    assert_eq!(app.tab_previews.len(), 1);
    assert_eq!(app.tab_previews[0].hash, first_hash);
    assert_eq!(
        app.tab_previews[0].pane.session_generation,
        first_generation
    );
}

#[test]
fn full_refresh_preview_force_keeps_hash_and_refreshes_html_surface() {
    let mut app = make_app();
    let path = std::path::Path::new("/tmp/forced.html");
    let source = "<p>Stable</p>";

    app.full_refresh_preview(path, source, false, 4);
    let first_hash = app.tab_previews[0].hash;
    let first_generation = app.tab_previews[0].pane.session_generation;
    app.full_refresh_preview(path, source, true, 4);

    assert_eq!(app.tab_previews.len(), 1);
    assert_eq!(app.tab_previews[0].hash, first_hash);
    assert!(app.tab_previews[0].pane.session_generation > first_generation);
    assert!(app.tab_previews[0].pane.has_html_browser());
}

#[test]
fn full_refresh_preview_reports_invalid_html_origin_without_rendering() {
    let mut app = make_app();
    let path = std::path::PathBuf::from("/tmp/invalid-origin.html");
    app.state.url_tab.open_source(
        crate::state::HtmlSource {
            raw_html: String::new(),
            source_url: "not-a-url".to_owned(),
            origin: "not-a-url".to_owned(),
        },
        path.clone(),
    );

    app.full_refresh_preview(&path, "<p>Broken</p>", false, 4);

    assert!(app.tab_previews.is_empty());
    assert!(app.state.layout.status_message.is_some());
}
