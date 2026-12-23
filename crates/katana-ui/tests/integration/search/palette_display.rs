use super::*;

#[test]
fn test_integration_command_palette_ui() {
    /* WHY: Full UI integration: verify that opening the palette, searching, and clicking a result dispatches the correct action. */
    use egui_kittest::Harness;
    use katana_core::ai::AiProviderRegistry;
    use katana_core::plugin::PluginRegistry;
    use katana_ui::app_state::{AppAction, AppState};
    use katana_ui::shell::KatanaApp;

    let settings_dir = tempfile::tempdir().expect("palette settings directory");
    let settings_path = settings_dir.path().join("settings.json");

    let sp_clone = settings_path.clone();
    let mut harness = Harness::builder().build_eframe(move |_cc| {
        let mut state = AppState::new(
            AiProviderRegistry::new(),
            PluginRegistry::new(),
            katana_platform::SettingsService::new(Box::new(
                katana_platform::JsonFileRepository::new(sp_clone.clone()),
            )),
            std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
        );
        state.config.settings.settings_mut().terms_accepted_version =
            Some(katana_ui::about_info::APP_VERSION.to_string());
        state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
            katana_platform::workspace::JsonWorkspaceRepository::new(
                sp_clone.with_file_name("workspace.json"),
            ),
        ));

        let mut app = KatanaApp::new(state);
        app.disable_update_check_for_test();
        app.skip_splash();
        app
    });

    harness.step();

    // 1. Open Palette
    harness
        .state_mut()
        .trigger_action(AppAction::ToggleCommandPalette);
    harness.step();
    harness.step();

    assert!(harness.state().app_state_for_test().command_palette.is_open);

    // 2. Type query (triggers search)
    {
        let cp_state = &mut harness.state_mut().app_state_mut().command_palette;
        cp_state.current_query = "> Settings".into();
        cp_state.results.clear(); // force re-search
    }
    harness.step();

    // 3. Verify results are populated in UI and Select
    harness
        .get_all_by_value("Settings")
        .next()
        .expect("Should find Settings label in search results")
        .click();
    harness.step();
    harness.step();
    harness.step();

    // Palette should be closed
    assert!(!harness.state().app_state_for_test().command_palette.is_open);

    // Settings should be open
    assert!(harness.state().app_state_for_test().layout.show_settings);

    let _ = std::fs::remove_file(&settings_path);
}
