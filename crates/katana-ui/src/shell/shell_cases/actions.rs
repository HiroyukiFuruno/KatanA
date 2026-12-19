use super::*;

#[test]
fn process_action_close_document_removes_tab() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path.clone(), true);
    assert_eq!(app.state.document.open_documents.len(), 1);

    app.process_action(&egui::Context::default(), AppAction::CloseDocument(0));
    assert!(app.state.document.open_documents.is_empty());
    assert!(app.state.document.active_doc_idx.is_none());
}

#[test]
fn process_action_close_document_out_of_bounds_does_nothing() {
    let mut app = make_app();
    app.process_action(&egui::Context::default(), AppAction::CloseDocument(99));
    assert!(app.state.document.open_documents.is_empty());
}

#[test]
fn process_action_refresh_diagrams_does_not_crash() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path.clone(), true);

    app.process_action(&egui::Context::default(), AppAction::RefreshDiagrams);
}

#[test]
fn process_action_export_document_logs() {
    let mut app = make_app();
    app.process_action(
        &egui::Context::default(),
        AppAction::ExportDocument(crate::app_state::ExportFormat::Html),
    );
}

#[test]
fn process_action_export_pdf_uses_native_export_dialog() {
    let _env_lock = HEADLESS_ENV_LOCK.lock().unwrap();
    let _env = HeadlessEnvGuard::new();
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path, true);

    app.process_action(
        &egui::Context::default(),
        AppAction::ExportDocument(crate::app_state::ExportFormat::Pdf),
    );
    assert!(matches!(
        app.pending_dialog_action,
        Some(AppAction::PickExportDocument { ref ext, .. }) if ext == "pdf"
    ));
}

#[test]
fn process_action_export_png_uses_native_export_dialog() {
    let _env_lock = HEADLESS_ENV_LOCK.lock().unwrap();
    let _env = HeadlessEnvGuard::new();
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test.md");
    app.handle_select_document(path, true);

    app.process_action(
        &egui::Context::default(),
        AppAction::ExportDocument(crate::app_state::ExportFormat::Png),
    );
    assert!(matches!(
        app.pending_dialog_action,
        Some(AppAction::PickExportDocument { ref ext, .. }) if ext == "png"
    ));
}

#[test]
fn process_action_refresh_diagrams_no_doc_does_nothing() {
    let mut app = make_app();
    app.process_action(&egui::Context::default(), AppAction::RefreshDiagrams);
}

#[test]
fn process_action_refresh_diagrams_clears_texture_handles() {
    let mut app = make_app();
    let dir = make_temp_workspace();
    let path = dir.path().join("test_textures.md");
    std::fs::write(&path, "# Something").unwrap();
    app.handle_select_document(path.clone(), true);

    let ctx = egui::Context::default();
    let dummy_img = egui::ColorImage::example();
    let texture = ctx.load_texture("fake", dummy_img, egui::TextureOptions::LINEAR);
    populate_texture(&mut app, &path, &texture);
    app.process_action(&ctx, AppAction::RefreshDiagrams);

    let tab = app.tab_previews.iter().find(|p| p.path == path).unwrap();
    assert!(
        tab.pane
            .viewer_states
            .iter()
            .all(|viewer| viewer.texture.is_none()),
        "Texture cache inside viewer states must be cleared!"
    );
    assert!(
        tab.pane.fullscreen_viewer_state.texture.is_none(),
        "Fullscreen texture cache must be cleared!"
    );
}

fn populate_texture(app: &mut KatanaApp, path: &std::path::Path, texture: &egui::TextureHandle) {
    if let Some(tab) = app.tab_previews.iter_mut().find(|p| p.path == path) {
        tab.pane
            .viewer_states
            .push(crate::preview_pane::ViewerState {
                zoom: 1.0,
                pan: egui::Vec2::ZERO,
                texture: Some(texture.clone()),
                texture_source_size: None,
                texture_background: None,
                texture_identity: None,
                closing_since: None,
            });
        tab.pane.fullscreen_viewer_state.texture = Some(texture.clone());
    } else {
        panic!("Tab not found");
    }
}
