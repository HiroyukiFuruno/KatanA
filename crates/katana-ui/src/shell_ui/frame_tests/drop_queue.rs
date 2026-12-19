use super::*;
fn app_for_drop_tests() -> KatanaApp {
    let mut state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

fn raw_input_with_dropped_path(path: PathBuf) -> egui::RawInput {
    egui::RawInput {
        dropped_files: vec![std::sync::Arc::new(TestDroppedFile(path))],
        ..Default::default()
    }
}

#[derive(Debug)]
struct TestDroppedFile(PathBuf);

impl egui::DroppedFile for TestDroppedFile {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

#[test]
fn dropped_file_queue_ignores_unconfigured_extension() {
    let ctx = test_context();
    let mut app = app_for_drop_tests();
    let dir = tempfile::tempdir().unwrap();
    let file_path = dir.path().join("note.rs");
    std::fs::write(&file_path, "fn main() {}").unwrap();

    let _ = ctx.run_ui(raw_input_with_dropped_path(file_path), |ctx| {
        dropped_files::DroppedFileOps::queue(&mut app, ctx);
    });

    assert!(matches!(
        app.pending_action,
        crate::app_state::AppAction::None
    ));
}

#[test]
fn dropped_file_queue_accepts_configured_extension() {
    let ctx = test_context();
    let mut app = app_for_drop_tests();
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

    let _ = ctx.run_ui(raw_input_with_dropped_path(file_path.clone()), |ctx| {
        dropped_files::DroppedFileOps::queue(&mut app, ctx);
    });

    assert!(matches!(
        app.pending_action,
        crate::app_state::AppAction::OpenDroppedFiles(ref paths) if paths == &vec![file_path]
    ));
}
