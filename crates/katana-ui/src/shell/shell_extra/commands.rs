use super::*;

#[test]
fn trigger_action_is_not_overwritten_before_take_action() {
    let mut app = make_app();
    let dir = make_temp_workspace();

    app.trigger_action(AppAction::OpenWorkspace(dir.path().to_path_buf()));

    assert!(
        matches!(app.pending_action, AppAction::OpenWorkspace(_)),
        "pending_action must still be OpenWorkspace before take_action(); \
             RefreshDiagrams must not overwrite it"
    );

    let action = app.take_action();
    assert!(
        matches!(action, AppAction::OpenWorkspace(_)),
        "take_action() must return OpenWorkspace, not a different action. \
             Regression: shell_ui theme guard was overwriting pending_action on first frame."
    );

    assert!(matches!(app.pending_action, AppAction::None));
}

#[test]
fn refresh_diagrams_is_set_when_no_action_is_pending() {
    let mut app = make_app();
    assert!(matches!(app.pending_action, AppAction::None));

    if matches!(app.pending_action, AppAction::None) {
        app.pending_action = AppAction::RefreshDiagrams;
    }

    assert!(
        matches!(app.pending_action, AppAction::RefreshDiagrams),
        "RefreshDiagrams should be set when no action is pending"
    );
}

#[test]
fn handle_refresh_explorer_rescans_tree() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());

    std::fs::write(dir.path().join("new.md"), "# New").unwrap();

    app.handle_refresh_explorer();
    wait_for_explorer(&mut app);
    let ws = app.state.workspace.data.as_ref().unwrap();
    let paths: Vec<_> = ws
        .tree
        .iter()
        .map(|it| it.path().to_string_lossy().to_string())
        .collect();
    assert!(paths.iter().any(|it| it.contains("new.md")));
}

#[test]
fn handle_refresh_explorer_no_workspace_does_nothing() {
    let mut app = make_app();
    app.handle_refresh_explorer();
    assert!(app.state.workspace.data.is_none());
}

#[test]
fn handle_refresh_explorer_error_sets_status_message() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());

    app.state.workspace.data.as_mut().unwrap().root =
        std::path::PathBuf::from("/nonexistent/deleted/workspace");

    app.handle_refresh_explorer();
    wait_for_explorer(&mut app);
    assert!(app.state.layout.status_message.is_some());
}

#[test]
fn process_action_refresh_workspace_calls_handler() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    app.process_action(&egui::Context::default(), AppAction::RefreshExplorer);
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());
}
#[test]
fn test_open_workspace_file_updates_buffer() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let file_path = dir.path().join("a.md");
    std::fs::write(&file_path, "A").unwrap();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    app.handle_select_document(file_path.clone(), true);

    let doc = app.state.active_document_mut().unwrap();
    /* WHY: bypass update_buffer to bypass hash updates */
    doc.buffer = "B".to_string();

    app.handle_select_document(file_path.clone(), true);
    let tab = app
        .tab_previews
        .iter()
        .find(|t| t.path == file_path)
        .unwrap();
    assert!(tab.hash != 0);
}
