use super::*;
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::sync::Arc;

const CHILD: &str = "KATANA_UPDATE_FAILURE_CHILD";
const HELPER_TIMEOUT_SECS: u64 = 15;
#[cfg(unix)]
const HELPER_PERMISSIONS: u32 = 0o700;

fn create_app() -> KatanaApp {
    let state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

struct FailingSaveRepository;

impl katana_platform::SettingsRepository for FailingSaveRepository {
    fn load(&self) -> katana_platform::AppSettings {
        katana_platform::AppSettings::default()
    }

    fn save(&self, _settings: &katana_platform::AppSettings) -> anyhow::Result<()> {
        anyhow::bail!("simulated settings save failure")
    }

    fn load_workspace_state(&self, _workspace_key: &str) -> Option<String> {
        None
    }

    fn save_workspace_state(&self, _workspace_key: &str, _state_json: &str) -> anyhow::Result<()> {
        anyhow::bail!("simulated workspace save failure")
    }
}

fn create_app_with_failing_save_repository() -> KatanaApp {
    let state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::new(Box::new(FailingSaveRepository)),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

include!("dispatch_failure_tests.rs");
include!("dispatch_persistence_tests.rs");
