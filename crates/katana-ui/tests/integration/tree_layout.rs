#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
    use katana_ui::app_state::{AppAction, AppState};
    use katana_ui::shell::KatanaApp;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn unique_temp_path(prefix: &str) -> std::path::PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), id))
    }

    fn setup_harness() -> Harness<'static, KatanaApp> {
        let settings_path = unique_temp_path("katana_test_layout").join("settings.json");
        let _ = std::fs::remove_file(&settings_path);

        Harness::builder().build_eframe(move |cc| {
            katana_ui::font_loader::SystemFontLoader::setup_fonts(
                &cc.egui_ctx,
                katana_core::markdown::color_preset::DiagramColorPreset::current(),
                None,
                None,
            );
            let ai_registry = AiProviderRegistry::new();
            let plugin_registry = PluginRegistry::new();
            let mut state = AppState::new(
                ai_registry,
                plugin_registry,
                katana_platform::SettingsService::new(Box::new(
                    katana_platform::JsonFileRepository::new(settings_path.clone()),
                )),
                std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
            );
            state.config.settings.settings_mut().terms_accepted_version =
                Some(katana_ui::about_info::APP_VERSION.to_string());
            state
                .config
                .settings
                .settings_mut()
                .updates
                .previous_app_version = Some(katana_ui::about_info::APP_VERSION.to_string());
            state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(
                Box::new(katana_platform::workspace::JsonWorkspaceRepository::new(
                    settings_path.with_file_name("workspace.json"),
                )),
            );
            let mut app = KatanaApp::new(state);
            assert!(!app.needs_changelog_for_test());
            app.disable_update_check_for_test();
            app.skip_splash();
            app
        })
    }

    #[test]
    fn test_tree_entry_alignment_regression() {
        let mut harness = setup_harness();

        let temp_dir = unique_temp_path("katana_layout_repro");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let sub_dir = temp_dir.join("aa_dir");
        std::fs::create_dir_all(&sub_dir).unwrap();
        std::fs::write(sub_dir.join("child.md"), "test").unwrap();

        let root_file = temp_dir.join("zz_file.md");
        std::fs::write(&root_file, "# Root").unwrap();

        harness
            .state_mut()
            .trigger_action(AppAction::OpenWorkspace(temp_dir.clone()));

        for attempt in 0..100 {
            harness.step();
            if !harness.state_mut().app_state_mut().workspace.is_loading
                && harness.state_mut().app_state_mut().workspace.data.is_some()
            {
                break;
            }
            if attempt < 5 {
                std::thread::yield_now();
            } else {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
        harness.step();

        let workspace = &harness.state_mut().app_state_mut().workspace;
        assert!(!workspace.is_loading, "workspace load did not finish");
        assert_eq!(
            workspace.data.as_ref().expect("workspace should load").root,
            temp_dir,
            "layout must use its own workspace"
        );

        let all_labels: Vec<_> = harness
            .get_all_by_role(egui::accesskit::Role::Label)
            .collect();
        let dir_node = all_labels
            .iter()
            .find(|n| n.value().as_deref() == Some("aa_dir"))
            .expect("should find aa_dir label");

        let file_node = all_labels
            .iter()
            .find(|n| n.value().as_deref() == Some("zz_file.md"))
            .expect("should find zz_file.md label");

        let dir_rect = dir_node.rect();
        let file_rect = file_node.rect();

        println!("Dir rect: {:?}", dir_rect);
        println!("File rect: {:?}", file_rect);

        let diff = (dir_rect.min.x - file_rect.min.x).abs();
        assert!(
            diff <= 2.0,
            "Alignment mismatch at level 0: dir.x={}, file.x={}, diff={}",
            dir_rect.min.x,
            file_rect.min.x,
            diff
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
