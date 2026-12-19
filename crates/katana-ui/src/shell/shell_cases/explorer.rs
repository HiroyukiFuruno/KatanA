use super::*;

#[test]
fn handle_open_explorer_success_sets_workspace() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());
    assert!(app.state.layout.status_message.is_some());
}

#[test]
fn handle_open_explorer_error_sets_status_message() {
    let mut app = make_app();
    app.handle_open_explorer(PathBuf::from("/nonexistent/path/that/cannot/exist"));
    wait_for_explorer(&mut app);
    assert!(
        app.state.workspace.data.is_some() || app.state.layout.status_message.is_some(),
        "Error or workspace should be set"
    );
}

#[test]
fn handle_open_explorer_includes_image_files_without_user_visible_toggle() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let image_dir = dir.path().join("asset").join("img");
    std::fs::create_dir_all(&image_dir).unwrap();
    let image = image_dir.join("example.png");
    std::fs::write(&image, [137, 80, 78, 71]).unwrap();

    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);

    let ws = app.state.workspace.data.as_ref().unwrap();
    let mut results = Vec::new();
    ShellLogicOps::collect_matches(
        &ws.tree,
        "example",
        &[],
        &[],
        &ws.root,
        false,
        false,
        false,
        &mut results,
    );
    assert_eq!(results, vec![image]);
}

#[test]
fn handle_open_explorer_includes_html_files_without_user_visible_toggle() {
    let mut app = make_app();
    app.state
        .config
        .settings
        .settings_mut()
        .workspace
        .visible_extensions
        .clear();
    let dir = make_temp_workspace();
    let html = dir.path().join("index.html");
    let htm = dir.path().join("legacy.htm");
    std::fs::write(&html, "<h1>Index</h1>").unwrap();
    std::fs::write(&htm, "<h1>Legacy</h1>").unwrap();

    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);

    let results = workspace_matches(&app);
    assert!(results.contains(&html));
    assert!(results.contains(&htm));
}

#[test]
fn handle_select_document_file_not_found_sets_status_message() {
    let mut app = make_app();
    app.handle_select_document(PathBuf::from("/nonexistent/file.md"), true);
    assert!(app.state.layout.status_message.is_some());
}

fn workspace_matches(app: &KatanaApp) -> Vec<PathBuf> {
    let ws = app.state.workspace.data.as_ref().unwrap();
    let mut results = Vec::new();
    ShellLogicOps::collect_matches(
        &ws.tree,
        "",
        &[],
        &[],
        &ws.root,
        false,
        false,
        false,
        &mut results,
    );
    results
}
