use super::*;

#[test]
fn test_integration_command_palette_keyboard_navigation() {
    /* WHY: Verify that arrow keys correctly update the selection index in the palette UI. */
    use egui_kittest::Harness;
    use katana_core::ai::AiProviderRegistry;
    use katana_core::plugin::PluginRegistry;
    use katana_ui::app_state::{AppAction, AppState};
    use katana_ui::shell::KatanaApp;

    let settings_dir = tempfile::tempdir().expect("palette settings directory");
    let settings_path = settings_dir.path().join("settings.json");

    let sp_clone = settings_path.clone();
    let mut harness = Harness::builder().build_eframe(move |_cc| {
        katana_ui::font_loader::SystemFontLoader::setup_fonts(
            &_cc.egui_ctx,
            katana_core::markdown::color_preset::DiagramColorPreset::current(),
            None,
            None,
        );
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
        .trigger_action(AppAction::ToggleKatanaCommandPalette);
    harness.step();

    // 2. Initial selection is 0
    assert_eq!(
        harness
            .state()
            .app_state_for_test()
            .command_palette
            .selected_index,
        0
    );

    // 3. Move Down
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    assert_eq!(
        harness
            .state()
            .app_state_for_test()
            .command_palette
            .selected_index,
        1
    );

    // 4. Move Up
    harness.key_press(egui::Key::ArrowUp);
    harness.step();
    assert_eq!(
        harness
            .state()
            .app_state_for_test()
            .command_palette
            .selected_index,
        0
    );

    // 5. Confirm (Enter)
    harness.key_press(egui::Key::Enter);
    harness.step();
    harness.step();

    assert!(!harness.state().app_state_for_test().command_palette.is_open);
    assert!(harness.state().app_state_for_test().layout.show_settings);

    // 6. Test Dismissal (Escape)
    harness
        .state_mut()
        .trigger_action(AppAction::ToggleCommandPalette);
    harness.step();
    assert!(harness.state().app_state_for_test().command_palette.is_open);
    harness.key_press(egui::Key::Escape);
    harness.step();
    assert!(!harness.state().app_state_for_test().command_palette.is_open);

    let _ = std::fs::remove_file(&settings_path);
}

#[test]
fn test_keyboard_navigation_state() {
    /* WHY: Low-level state check: ensure move_up/move_down wrap around correctly in CommandPaletteState. */
    let mut state = CommandPaletteState {
        results: vec![
            CommandPaletteResult {
                id: "1".into(),
                label: "Item 1".into(),
                secondary_label: None,
                shortcut: None,
                score: 1.0,
                kind: CommandPaletteResultKind::Action,
                execute_payload: CommandPaletteExecutePayload::DispatchAppAction(
                    AppAction::ToggleSettings,
                ),
            },
            CommandPaletteResult {
                id: "2".into(),
                label: "Item 2".into(),
                secondary_label: None,
                shortcut: None,
                score: 0.9,
                kind: CommandPaletteResultKind::Action,
                execute_payload: CommandPaletteExecutePayload::DispatchAppAction(
                    AppAction::ToggleExplorer,
                ),
            },
        ],
        ..Default::default()
    };

    assert_eq!(state.selected_index, 0);

    state.move_down();
    assert_eq!(state.selected_index, 1);

    state.move_down();
    assert_eq!(state.selected_index, 0);

    state.move_up();
    assert_eq!(state.selected_index, 1);

    state.move_up();
    assert_eq!(state.selected_index, 0);
}
