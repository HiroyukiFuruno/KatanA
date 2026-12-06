use super::*;
use katana_core::document::Document;
use std::path::PathBuf;

fn app_with_four_documents() -> KatanaApp {
    let mut state = crate::app_state::AppState::new(
        Default::default(),
        Default::default(),
        katana_platform::SettingsService::new(Box::new(katana_platform::InMemoryRepository)),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    let mut app = KatanaApp::new(state);

    for (path, is_pinned) in [
        ("/one.md", true),
        ("/two.md", false),
        ("/three.md", false),
        ("/four.md", true),
    ] {
        let mut document = Document::new(path, "");
        document.is_pinned = is_pinned;
        app.state.document.open_documents.push(document);
    }
    app.state.document.active_doc_idx = Some(2);
    app
}

fn paths(app: &KatanaApp) -> Vec<PathBuf> {
    app.state
        .document
        .open_documents
        .iter()
        .map(|document| document.path.clone())
        .collect()
}

fn closed_paths(app: &KatanaApp) -> Vec<(PathBuf, bool)> {
    app.state
        .document
        .recently_closed_tabs
        .iter()
        .cloned()
        .collect()
}

#[test]
fn close_all_keeps_pinned_order_resets_active_and_records_closed_order() {
    let mut app = app_with_four_documents();

    app.handle_action_close_all_documents();

    assert_eq!(
        paths(&app),
        [PathBuf::from("/one.md"), PathBuf::from("/four.md")]
    );
    assert_eq!(app.state.document.active_doc_idx, Some(0));
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/one.md")));
    assert_eq!(
        closed_paths(&app),
        [
            (PathBuf::from("/two.md"), false),
            (PathBuf::from("/three.md"), false),
        ]
    );
}

#[test]
fn close_to_right_keeps_active_path_and_records_closed_order() {
    let mut app = app_with_four_documents();
    app.state.document.active_doc_idx = Some(3);

    app.handle_action_close_to_right(1);

    assert_eq!(
        paths(&app),
        [
            PathBuf::from("/one.md"),
            PathBuf::from("/two.md"),
            PathBuf::from("/four.md"),
        ]
    );
    assert_eq!(app.state.document.active_doc_idx, Some(2));
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/four.md")));
    assert_eq!(closed_paths(&app), [(PathBuf::from("/three.md"), false)]);
}

#[test]
fn close_to_left_keeps_active_path_and_records_closed_order() {
    let mut app = app_with_four_documents();
    app.state.document.active_doc_idx = Some(3);

    app.handle_action_close_to_left(2);

    assert_eq!(
        paths(&app),
        [
            PathBuf::from("/one.md"),
            PathBuf::from("/three.md"),
            PathBuf::from("/four.md"),
        ]
    );
    assert_eq!(app.state.document.active_doc_idx, Some(2));
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/four.md")));
    assert_eq!(closed_paths(&app), [(PathBuf::from("/two.md"), false)]);
}
