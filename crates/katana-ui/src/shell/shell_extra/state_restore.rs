use super::*;

#[test]
fn opening_workspace_clears_workspace_scoped_search_results() {
    let mut app = make_app();
    seed_workspace_search(&mut app);
    let dir = make_temp_workspace();

    app.handle_open_explorer(dir.path().to_path_buf());

    assert!(app.state.search.filter_cache.is_none());
    assert!(app.state.search.last_params.is_none());
    assert!(app.state.search.results.is_empty());
    assert!(app.state.search.md_last_params.is_none());
    assert!(app.state.search.md_results.is_empty());
}

fn seed_workspace_search(app: &mut KatanaApp) {
    app.state.search.filter_cache = Some((
        SearchParams::default(),
        std::collections::HashSet::from([PathBuf::from("/workspace-a/file.md")]),
    ));
    app.state.search.last_params = Some((
        SearchParams::default(),
        String::new(),
        String::new(),
        Some(PathBuf::from("/workspace-a")),
    ));
    app.state.search.results = vec![PathBuf::from("/workspace-a/file.md")];
    app.state.search.md_last_params =
        Some((SearchParams::default(), Some(PathBuf::from("/workspace-a"))));
    app.state.search.md_results = vec![katana_core::search::SearchResult {
        file_path: PathBuf::from("/workspace-a/file.md"),
        line_number: 0,
        start_col: 0,
        end_col: 1,
        snippet: "x".to_string(),
    }];
}
#[test]
fn app_startup_clears_transient_workspace_restore_state() {
    let dir = tempfile::tempdir().unwrap();
    let temp_path = dir.path().join("katana-transient-workspace-test");
    std::fs::create_dir_all(&temp_path).unwrap();
    let temp_text = temp_path.display().to_string();
    let mut state =
        make_state_with_global_workspace(katana_platform::workspace::GlobalWorkspaceState {
            persisted: vec![temp_text.clone(), "/workspace/real".to_string()],
            histories: vec![temp_text.clone(), "/workspace/real".to_string()],
            open_workspace_tabs: vec![temp_text.clone()],
            active_workspace: Some(temp_text.clone()),
        });
    {
        let settings = state.config.settings.settings_mut();
        settings.workspace.last_workspace = Some(temp_text.clone());
        settings.workspace.open_tabs = vec![temp_path.join("missing.md").display().to_string()];
        settings.workspace.active_tab_idx = Some(0);
    }

    let app = KatanaApp::new(state);

    assert_transient_restore_cleared(&app);
}
fn assert_transient_restore_cleared(app: &KatanaApp) {
    let global = app.state.global_workspace.state();
    let settings = &app.state.config.settings.settings().workspace;
    assert_eq!(global.persisted, vec!["/workspace/real".to_string()]);
    assert_eq!(global.histories, vec!["/workspace/real".to_string()]);
    assert!(settings.last_workspace.is_none());
    assert!(settings.open_tabs.is_empty());
    assert!(global.open_workspace_tabs.is_empty());
    assert!(global.active_workspace.is_none());
    assert!(matches!(app.pending_action, AppAction::None));
}

#[test]
fn app_startup_restores_active_workspace_tab_from_workspace_json() {
    let dir = make_non_transient_tempdir();
    let workspace_a = dir.path().join("workspace-a");
    let workspace_b = dir.path().join("workspace-b");
    std::fs::create_dir_all(&workspace_a).unwrap();
    std::fs::create_dir_all(&workspace_b).unwrap();
    let workspace_a_text = workspace_a.display().to_string();
    let workspace_b_text = workspace_b.display().to_string();
    let state =
        make_state_with_global_workspace(katana_platform::workspace::GlobalWorkspaceState {
            open_workspace_tabs: vec![workspace_a_text, workspace_b_text.clone()],
            active_workspace: Some(workspace_b_text.clone()),
            ..katana_platform::workspace::GlobalWorkspaceState::default()
        });

    let app = KatanaApp::new(state);

    assert!(matches!(
        app.pending_action,
        AppAction::OpenWorkspace(ref path) if path == &std::path::PathBuf::from(workspace_b_text)
    ));
}

#[test]
fn app_startup_prunes_missing_workspace_tabs() {
    let dir = make_non_transient_tempdir();
    let existing_workspace = dir.path().join("workspace-a");
    let missing_workspace = dir.path().join("workspace-missing");
    std::fs::create_dir_all(&existing_workspace).unwrap();
    let existing_workspace_text = existing_workspace.display().to_string();
    let missing_workspace_text = missing_workspace.display().to_string();
    let state =
        make_state_with_global_workspace(katana_platform::workspace::GlobalWorkspaceState {
            open_workspace_tabs: vec![
                existing_workspace_text.clone(),
                missing_workspace_text.clone(),
            ],
            active_workspace: Some(missing_workspace_text),
            ..katana_platform::workspace::GlobalWorkspaceState::default()
        });

    let app = KatanaApp::new(state);

    assert_remaining_workspace(&app, existing_workspace_text);
}
fn assert_remaining_workspace(app: &KatanaApp, existing_workspace_text: String) {
    assert_eq!(
        app.state.global_workspace.state().open_workspace_tabs,
        vec![existing_workspace_text.clone()]
    );
    assert!(
        app.state
            .global_workspace
            .state()
            .active_workspace
            .is_none()
    );
    assert!(matches!(
        app.pending_action,
        AppAction::OpenWorkspace(ref path)
            if path == &std::path::PathBuf::from(existing_workspace_text)
    ));
}
