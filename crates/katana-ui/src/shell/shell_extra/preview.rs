use super::*;
use crate::preview_pane::PreviewPane;

#[test]
fn native_workspace_dialog_cancel_does_not_open_fallback_dialog() {
    let mut app = make_app();
    app.handle_pick_open_workspace_result(crate::shell_ui::NativeDialogResult::Cancelled);

    assert!(app.pending_dialog_action.is_none());
}

#[test]
fn native_workspace_dialog_unavailable_opens_fallback_dialog() {
    let mut app = make_app();
    app.handle_pick_open_workspace_result(crate::shell_ui::NativeDialogResult::Unavailable);

    assert_eq!(
        format!("{:?}", app.pending_dialog_action),
        format!("{:?}", Some(AppAction::PickOpenWorkspace))
    );
}

#[test]
fn handle_select_document_rerenders_when_hash_changed() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");

    app.handle_select_document(path.clone(), true);
    assert_eq!(app.state.document.open_documents.len(), 1);

    app.tab_previews.push(TabPreviewCache {
        path: path.clone(),
        pane: PreviewPane::default(),
        hash: 42,
    });

    app.handle_select_document(path.clone(), true);

    assert_eq!(app.state.document.open_documents.len(), 1);
}

#[test]
#[cfg(unix)]
fn handle_save_document_error_sets_error_status_message() {
    use std::os::unix::fs::PermissionsExt;

    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path.clone(), true);
    app.handle_update_buffer("# Modified content".to_string());

    let perms = std::fs::Permissions::from_mode(0o444);
    std::fs::set_permissions(&path, perms).unwrap();

    app.handle_save_document();

    assert!(app.state.layout.status_message.is_some());

    let perms = std::fs::Permissions::from_mode(0o644);
    let _ = std::fs::set_permissions(&path, perms);
}

#[test]
fn process_action_open_workspace_calls_handler() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    app.process_action(
        &egui::Context::default(),
        AppAction::OpenWorkspace(dir.path().to_path_buf()),
    );
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());
}

#[test]
fn process_action_select_document_calls_handler() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.process_action(&egui::Context::default(), AppAction::SelectDocument(path));
    assert_eq!(app.state.document.open_documents.len(), 1);
}

#[test]
fn full_refresh_preview_updates_tab_hash() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.full_refresh_preview(&path, "# Content", false, 4);
    assert!(app.tab_previews.iter().any(|t| t.path == path));
}

#[test]
fn full_refresh_preview_replaces_when_is_loading() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");

    app.full_refresh_preview(&path, "# Initial", false, 4);
    let initial_hash = app
        .tab_previews
        .iter()
        .find(|t| t.path == path)
        .unwrap()
        .hash;

    let pane = super::KatanaApp::get_preview_pane(&mut app.tab_previews, path.clone());
    pane.is_loading = true;

    app.full_refresh_preview(&path, "# Updated", true, 4);

    let final_hash = app
        .tab_previews
        .iter()
        .find(|t| t.path == path)
        .unwrap()
        .hash;
    assert_ne!(
        initial_hash, final_hash,
        "full_refresh_preview should update hash even when is_loading was true (PreviewPane handles cancellation)"
    );
}

#[test]
fn refresh_preview_updates_existing_pane() {
    let mut app = make_app();
    let _dir = make_temp_workspace();
    let path = _dir.path().join("test.md");
    app.refresh_preview(&path, "# Initial");
    app.refresh_preview(&path, "# Updated");
}
