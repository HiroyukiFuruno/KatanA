use super::tests::{make_temp_workspace, wait_for_explorer};
use super::*;
use crate::app::action::ActionOps;
use crate::app::document::DocumentOps;
use crate::app::export::ExportOps;
use crate::app::preview::PreviewOps;
use crate::app::update::UpdateOps;
use crate::app::workspace::WorkspaceOps;
use crate::shell_logic::ShellLogicOps;
use crate::state::SearchParams;
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::path::PathBuf;

fn make_app() -> KatanaApp {
    let mut app = super::tests::make_app();
    app.pending_action = AppAction::None;
    app
}

fn make_non_transient_tempdir() -> tempfile::TempDir {
    let parent = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("test-workspaces");
    std::fs::create_dir_all(&parent).unwrap();
    tempfile::Builder::new().tempdir_in(parent).unwrap()
}

fn make_state_with_global_workspace(
    workspace_state: katana_platform::workspace::GlobalWorkspaceState,
) -> AppState {
    let mut state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::new(workspace_state),
    ));
    state
}

struct FailingRepository;

impl katana_platform::SettingsRepository for FailingRepository {
    fn load(&self) -> katana_platform::settings::AppSettings {
        katana_platform::settings::AppSettings::default()
    }
    fn save(&self, _settings: &katana_platform::settings::AppSettings) -> anyhow::Result<()> {
        anyhow::bail!("simulated save failure")
    }

    fn load_workspace_state(&self, _workspace_key: &str) -> Option<String> {
        None
    }
    fn save_workspace_state(&self, _workspace_key: &str, _state_json: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

fn make_app_with_failing_repo() -> KatanaApp {
    let settings = katana_platform::SettingsService::new(Box::new(FailingRepository));
    let mut state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        settings,
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

#[test]
fn handle_open_explorer_save_error_does_not_panic() {
    let mut app = make_app_with_failing_repo();
    let dir = make_temp_workspace();
    app.handle_open_explorer(dir.path().to_path_buf());
    wait_for_explorer(&mut app);
    assert!(app.state.workspace.data.is_some());
}

#[test]
fn change_language_save_error_does_not_panic() {
    if run_language_change_test_in_child(
        "shell::tests_extra::change_language_save_error_does_not_panic",
        "KATANA_LANGUAGE_SAVE_ERROR_TEST_ISOLATED",
    ) {
        return;
    }
    let mut app = make_app_with_failing_repo();
    app.process_action(
        &egui::Context::default(),
        AppAction::ChangeLanguage("ja".to_string()),
    );
}

#[test]
fn test_poll_explorer_load_disconnect() {
    let mut state = AppState::new(
        katana_core::ai::AiProviderRegistry::default(),
        katana_core::plugin::PluginRegistry::default(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    let mut app = KatanaApp::new(state);

    let (tx, rx) = std::sync::mpsc::channel();
    app.explorer_rx = Some(rx);
    app.state.workspace.is_loading = true;

    drop(tx);

    let ui_ctx = egui::Context::default();
    app.poll_explorer_load(&ui_ctx);

    assert!(!app.state.workspace.is_loading);
}

use crate::app_state::AppState;

mod commands;
mod export_tasks;
mod html_export;
mod moves;
mod open;
mod preview;
mod state_restore;
mod updates;
