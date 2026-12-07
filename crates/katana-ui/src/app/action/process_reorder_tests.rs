use super::*;
use crate::state::document::TabGroup;
use katana_core::document::Document;
use std::path::PathBuf;

fn app() -> KatanaApp {
    let mut state = crate::app_state::AppState::new(
        Default::default(),
        Default::default(),
        katana_platform::SettingsService::new(Box::new(katana_platform::InMemoryRepository)),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

fn app_with_documents(
    documents: &[(&str, bool)],
    active_idx: usize,
    tab_groups: Vec<TabGroup>,
) -> KatanaApp {
    let mut app = app();
    for (path, is_pinned) in documents {
        let mut document = Document::new(*path, "");
        document.is_pinned = *is_pinned;
        app.state.document.open_documents.push(document);
    }
    app.state.document.active_doc_idx = Some(active_idx);
    app.state.document.tab_groups = tab_groups;
    app
}

fn app_with_virtual_documents() -> KatanaApp {
    app_with_documents(
        &[
            ("/keep.md", false),
            ("Katana://Demo/demo.md", false),
            ("Katana://Welcome/welcome.md", false),
        ],
        0,
        vec![
            group("demo", &["Katana://Demo/demo.md"]),
            group("virtual", &["Katana://Welcome/welcome.md"]),
            group("target", &["/keep.md"]),
        ],
    )
}

fn group(id: &str, members: &[&str]) -> TabGroup {
    TabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#4A90D9".into(),
        collapsed: false,
        members: members.iter().map(|member| (*member).into()).collect(),
    }
}

fn paths(app: &KatanaApp) -> Vec<PathBuf> {
    app.state
        .document
        .open_documents
        .iter()
        .map(|document| document.path.clone())
        .collect()
}

fn members(app: &KatanaApp, id: &str) -> Vec<String> {
    app.state
        .document
        .tab_groups
        .iter()
        .find(|group| group.id == id)
        .unwrap()
        .members
        .clone()
}

#[test]
fn same_position_reassigns_group_keeps_active_path_and_prioritizes_pinned_tabs() {
    let mut app = app_with_documents(
        &[
            ("/active.md", false),
            ("/pinned.md", true),
            ("/move.md", false),
        ],
        0,
        vec![
            group("source", &["/move.md"]),
            group("target", &["/active.md"]),
        ],
    );

    app.handle_action_reorder_document(2, 2, Some(Some("target".into())));

    assert_eq!(
        paths(&app),
        [
            PathBuf::from("/pinned.md"),
            PathBuf::from("/active.md"),
            PathBuf::from("/move.md"),
        ]
    );
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/active.md")));
    assert_eq!(app.state.document.active_doc_idx, Some(1));
    assert_eq!(members(&app, "target"), ["/active.md", "/move.md"]);
}

#[test]
fn different_position_reassigns_group_keeps_active_path_and_prioritizes_pinned_tabs() {
    let mut app = app_with_documents(
        &[
            ("/active.md", false),
            ("/move.md", false),
            ("/pinned.md", true),
        ],
        0,
        vec![
            group("source", &["/move.md"]),
            group("target", &["/active.md"]),
        ],
    );

    app.handle_action_reorder_document(1, 3, Some(Some("target".into())));

    assert_eq!(
        paths(&app),
        [
            PathBuf::from("/pinned.md"),
            PathBuf::from("/active.md"),
            PathBuf::from("/move.md"),
        ]
    );
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/active.md")));
    assert_eq!(app.state.document.active_doc_idx, Some(1));
    assert_eq!(members(&app, "target"), ["/active.md", "/move.md"]);
}

#[test]
fn demo_paths_do_not_move_and_other_virtual_paths_do_not_join_groups() {
    let mut app = app_with_virtual_documents();

    app.handle_action_reorder_document(1, 0, Some(Some("target".into())));
    assert_eq!(
        paths(&app),
        [
            PathBuf::from("/keep.md"),
            PathBuf::from("Katana://Demo/demo.md"),
            PathBuf::from("Katana://Welcome/welcome.md"),
        ]
    );

    app.handle_action_reorder_document(2, 0, Some(Some("target".into())));
    assert_eq!(
        paths(&app),
        [
            PathBuf::from("Katana://Welcome/welcome.md"),
            PathBuf::from("/keep.md"),
            PathBuf::from("Katana://Demo/demo.md"),
        ]
    );
    assert_eq!(app.state.active_path(), Some(PathBuf::from("/keep.md")));
    assert!(app.state.document.tab_groups.iter().all(|group| {
        !group
            .members
            .contains(&"Katana://Welcome/welcome.md".to_string())
    }));
}
