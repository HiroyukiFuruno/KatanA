use crate::linter_config_bridge::MarkdownLinterConfigOps;
use katana_core::workspace::Workspace;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

fn make_state() -> crate::app_state::AppState {
    crate::app_state::AppState::new(
        Default::default(),
        Default::default(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    )
}

fn make_workspace_state(dir: &tempfile::TempDir) -> crate::app_state::AppState {
    let mut state = make_state();
    state
        .config
        .settings
        .settings_mut()
        .linter
        .use_workspace_local_config = true;
    state.workspace.data = Some(Workspace::new(dir.path(), Vec::new()));
    state
}

include!("linter_config_loading_tests.rs");
include!("linter_config_override_tests.rs");
