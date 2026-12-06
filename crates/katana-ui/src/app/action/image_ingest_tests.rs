use super::*;
use crate::app::document::DocumentOps;
use crate::app_state::AppState;
use crate::shell::KatanaApp;
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::path::PathBuf;

fn make_app() -> KatanaApp {
    let mut state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

#[test]
fn test_resolve_image_ingest_paths() {
    let doc_path = PathBuf::from("/users/doc/notes.md");
    let (dest, md) =
        resolve_image_ingest_paths(&doc_path, "./asset/img", "img_{uuid}", "png", "1234");

    assert_eq!(dest, PathBuf::from("/users/doc/./asset/img/img_1234.png"));
    assert_eq!(md, "./asset/img/img_1234.png");
}

#[test]
fn test_resolve_image_ingest_paths_absolute() {
    let doc_path = PathBuf::from("/users/doc/notes.md");
    let (dest, md) = resolve_image_ingest_paths(&doc_path, "assets", "{uuid}", "jpg", "1234");

    assert_eq!(dest, PathBuf::from("/users/doc/assets/1234.jpg"));
    assert_eq!(md, "assets/1234.jpg");
}

#[test]
fn process_image_ingest_saves_asset_and_inserts_markdown() {
    let mut app = make_app();
    let temp_dir = tempfile::tempdir().unwrap();
    let doc_path = temp_dir.path().join("note.md");
    std::fs::write(&doc_path, "alpha").unwrap();
    app.handle_select_document(doc_path, true);

    app.process_image_ingest(b"image-bytes", "png");

    let doc = app.state.active_document().unwrap();
    assert!(doc.buffer.starts_with("alpha![](./asset/img/"));
    assert!(doc.buffer.ends_with(".png)"));

    let asset_dir = temp_dir.path().join("./asset/img");
    let asset_paths: Vec<_> = std::fs::read_dir(asset_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(asset_paths.len(), 1);
    assert_eq!(std::fs::read(&asset_paths[0]).unwrap(), b"image-bytes");
    assert!(matches!(
        app.pending_action,
        crate::app_state::AppAction::RefreshExplorer
    ));
}

#[test]
fn process_image_ingest_does_not_insert_markdown_when_save_fails() {
    let mut app = make_app();
    let temp_dir = tempfile::tempdir().unwrap();
    let doc_path = temp_dir.path().join("note.md");
    std::fs::write(&doc_path, "alpha").unwrap();
    std::fs::write(temp_dir.path().join("blocked"), "not a directory").unwrap();
    app.handle_select_document(doc_path, true);
    app.state
        .config
        .settings
        .settings_mut()
        .ingest
        .image_save_directory = "blocked/assets".to_owned();

    app.process_image_ingest(b"image-bytes", "png");

    assert_eq!(app.state.active_document().unwrap().buffer, "alpha");
    assert!(!matches!(
        app.pending_action,
        crate::app_state::AppAction::RefreshExplorer
    ));
}

#[test]
#[ignore = "uses the current OS clipboard; run manually while an image is copied"]
fn live_current_os_clipboard_image_ingest_inserts_markdown() {
    let mut app = make_app();
    let temp_dir = tempfile::tempdir().unwrap();
    let doc_path = temp_dir.path().join("note.md");
    std::fs::write(&doc_path, "alpha").unwrap();
    app.handle_select_document(doc_path, true);

    app.handle_action_ingest_clipboard_image();

    let doc = app.state.active_document().unwrap();
    assert!(doc.buffer.contains("![](./asset/img/"));
}
