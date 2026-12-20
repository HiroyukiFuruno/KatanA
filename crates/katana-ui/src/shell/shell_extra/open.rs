use super::*;

#[test]
fn test_lazy_loading_flow() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("lazy.md");
    std::fs::write(&path, "# Lazy content").unwrap();

    app.handle_select_document(path.clone(), false);
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert!(!app.state.document.open_documents[0].is_loaded);

    app.handle_select_document(path.clone(), true);
    assert!(app.state.document.open_documents[0].is_loaded);
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "# Lazy content"
    );
}

#[test]
fn test_auto_expansion_relative_path() {
    let mut app = make_app();
    app.handle_select_document(std::path::PathBuf::from("root_file.md"), true);
    assert!(app.state.workspace.expanded_directories.is_empty());
}

#[test]
fn test_handle_select_document_lazy_does_not_expand_parents() {
    let mut app = make_app();
    let path = std::path::PathBuf::from("/a/b/c.md");
    app.handle_select_document(path, false);

    assert!(
        app.state.workspace.expanded_directories.is_empty(),
        "Expanded directories should be empty on lazy load"
    );
}

#[test]
fn test_open_multiple_documents_activates_first_file() {
    let mut app = make_app();
    let temp_dir = std::env::temp_dir().join("katana_test_open_multi");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();
    let f1 = temp_dir.join("1.md");
    let f2 = temp_dir.join("2.md");
    std::fs::write(&f1, "# First").unwrap();
    std::fs::write(&f2, "# Second").unwrap();

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenMultipleDocuments(vec![f1.clone(), f2.clone()]),
    );

    while let Some(path) = app.pending_document_loads.pop_front() {
        app.handle_select_document(path, false);
    }

    assert_eq!(app.state.document.open_documents.len(), 2);
    assert!(app.state.document.open_documents[0].is_loaded);
    assert!(!app.state.document.open_documents[1].is_loaded);
    assert_eq!(app.state.document.active_doc_idx, Some(0));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn open_file_new_workspace_marks_temporary_root_and_selects_file() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let file_path = dir.path().join("test.md");

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenFileInNewWorkspace(file_path.clone()),
    );
    wait_for_explorer(&mut app);

    assert!(app.state.workspace.is_temporary_root(dir.path()));
    assert_eq!(app.state.active_path(), Some(file_path));
}

#[test]
fn open_file_current_workspace_without_workspace_creates_temporary_workspace() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let file_path = dir.path().join("test.md");

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenFileInCurrentWorkspace(file_path.clone()),
    );
    wait_for_explorer(&mut app);

    assert!(app.state.workspace.is_temporary_root(dir.path()));
    assert_eq!(app.state.active_path(), Some(file_path));
}

#[test]
fn open_file_temporary_workspace_is_not_saved_as_workspace_history() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let file_path = dir.path().join("test.md");
    let path_text = dir.path().display().to_string();
    {
        let global_state = app.state.global_workspace.state_mut();
        global_state.open_workspace_tabs = vec![path_text.clone()];
        global_state.active_workspace = Some(path_text.clone());
    }

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenFileInCurrentWorkspace(file_path.clone()),
    );
    wait_for_explorer(&mut app);
    app.save_workspace_state();

    let global = app.state.global_workspace.state();
    let settings = &app.state.config.settings.settings().workspace;
    assert!(!global.histories.contains(&path_text));
    assert!(!global.persisted.contains(&path_text));
    assert_ne!(settings.last_workspace.as_deref(), Some(path_text.as_str()));
    assert!(!global.open_workspace_tabs.contains(&path_text));
    assert_ne!(global.active_workspace.as_deref(), Some(path_text.as_str()));
}
