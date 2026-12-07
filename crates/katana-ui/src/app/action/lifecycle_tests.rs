use super::ActionOps;
use crate::app_state::AppState;
use crate::shell::KatanaApp;
use katana_core::{ai::AiProviderRegistry, document::Document, plugin::PluginRegistry};
use std::path::PathBuf;
use std::sync::Arc;

fn test_app() -> KatanaApp {
    let state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

fn changelog_path() -> PathBuf {
    PathBuf::from(concat!("Katana://ChangeLog v", env!("CARGO_PKG_VERSION")))
}

#[test]
fn changelog_success_reuses_existing_document() {
    let mut app = test_app();
    let path = changelog_path();
    app.state
        .document
        .open_documents
        .push(Document::new_empty(path.clone()));
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(crate::changelog::ChangelogEvent::Success(Vec::new()))
        .unwrap();
    app.changelog_rx = Some(rx);

    app.poll_changelog(&eframe::egui::Context::default());

    assert!(app.changelog_rx.is_none());
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.document.open_documents[0].path, path);
}

#[test]
fn changelog_success_creates_missing_document() {
    let mut app = test_app();
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(crate::changelog::ChangelogEvent::Success(Vec::new()))
        .unwrap();
    app.changelog_rx = Some(rx);

    app.poll_changelog(&eframe::egui::Context::default());

    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.document.open_documents[0].path, changelog_path());
}

#[test]
fn changelog_error_sets_status_without_document() {
    let mut app = test_app();
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(crate::changelog::ChangelogEvent::Error(
        "network".to_string(),
    ))
    .unwrap();
    app.changelog_rx = Some(rx);

    app.poll_changelog(&eframe::egui::Context::default());

    assert!(app.changelog_rx.is_none());
    assert!(app.state.document.open_documents.is_empty());
    let Some((message, status)) = app.state.layout.status_message.as_ref() else {
        panic!("expected changelog error status");
    };
    assert!(message.contains("network"));
    assert!(matches!(status, crate::app_state::StatusType::Error));
}
