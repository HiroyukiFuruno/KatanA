use super::*;

#[test]
fn open_file_respects_configured_visible_extension() {
    let mut app = make_app();
    app.state
        .config
        .settings
        .settings_mut()
        .workspace
        .visible_extensions
        .push("adr".to_string());
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("decision.adr");
    std::fs::write(&file_path, "# Decision").unwrap();

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenFileInCurrentWorkspace(file_path.clone()),
    );
    wait_for_explorer(&mut app);

    assert_eq!(app.state.active_path(), Some(file_path));
}

#[test]
fn open_file_rejects_unconfigured_extension() {
    let mut app = make_app();
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("note.rs");
    std::fs::write(&file_path, "fn main() {}").unwrap();

    app.process_action(
        &egui::Context::default(),
        AppAction::OpenFileInCurrentWorkspace(file_path),
    );

    assert!(app.state.workspace.data.is_none());
    assert!(app.state.document.open_documents.is_empty());
    assert!(matches!(
        app.state.layout.status_message.as_ref(),
        Some((_, crate::app_state::StatusType::Warning))
    ));
}

#[test]
fn move_fs_node_updates_open_document_path_without_confirmation() {
    let mut app = make_app();
    app.state
        .config
        .settings
        .settings_mut()
        .behavior
        .confirm_file_move = false;
    let dir = make_temp_workspace();
    let target_dir = dir.path().join("nested");
    std::fs::create_dir_all(&target_dir).unwrap();
    let source_path = dir.path().join("test.md");
    let target_path = target_dir.join("test.md");

    app.handle_select_document(source_path.clone(), true);
    app.process_action(
        &egui::Context::default(),
        AppAction::RequestMoveFsNode {
            source_path,
            target_dir,
        },
    );

    assert!(target_path.exists());
    assert_eq!(app.state.active_path(), Some(target_path));
}

#[test]
fn move_fs_node_moves_directory_without_confirmation() {
    let mut app = make_app();
    app.state
        .config
        .settings
        .settings_mut()
        .behavior
        .confirm_file_move = false;
    let dir = tempfile::tempdir().unwrap();
    let source_path = dir.path().join("source");
    let target_dir = dir.path().join("target");
    let target_path = target_dir.join("source");
    std::fs::create_dir_all(&source_path).unwrap();
    std::fs::create_dir_all(&target_dir).unwrap();
    std::fs::write(source_path.join("test.md"), "# Test").unwrap();

    app.process_action(
        &egui::Context::default(),
        AppAction::RequestMoveFsNode {
            source_path,
            target_dir,
        },
    );

    assert!(target_path.join("test.md").exists());
}

#[test]
fn move_fs_node_updates_image_reference_buffer() {
    let mut app = make_app();
    app.state
        .config
        .settings
        .settings_mut()
        .behavior
        .confirm_file_move = false;
    let dir = tempfile::tempdir().unwrap();
    let target_dir = dir.path().join("nested");
    std::fs::create_dir_all(&target_dir).unwrap();
    let source_path = dir.path().join("image.png");
    let target_path = target_dir.join("image.png");
    std::fs::write(&source_path, [137, 80, 78, 71]).unwrap();

    app.handle_select_document(source_path.clone(), true);
    app.process_action(
        &egui::Context::default(),
        AppAction::RequestMoveFsNode {
            source_path,
            target_dir,
        },
    );

    let doc = app.state.active_document().expect("active image document");
    assert_eq!(doc.path, target_path);
    assert!(doc.buffer.contains(&target_path.display().to_string()));
}
