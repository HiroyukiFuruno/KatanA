use katana_core::plugin::PluginRegistry;
use katana_platform::{CacheFacade, SettingsService};
use std::sync::Arc;

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum SettingsSection {
    #[default]
    Appearance,
    Behavior,
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum SettingsTab {
    #[default]
    Theme,
    Icons,
    Font,
    Layout,
    Workspace,
    Updates,
    Behavior,
    Shortcuts,
    Linter,
}

impl SettingsTab {
    pub const fn section(&self) -> SettingsSection {
        match self {
            Self::Theme | Self::Icons | Self::Font | Self::Layout => SettingsSection::Appearance,
            Self::Workspace | Self::Updates | Self::Behavior | Self::Shortcuts | Self::Linter => {
                SettingsSection::Behavior
            }
        }
    }
}

impl SettingsSection {
    pub const fn tabs(&self) -> &[SettingsTab] {
        match self {
            Self::Appearance => &[
                SettingsTab::Theme,
                SettingsTab::Icons,
                SettingsTab::Font,
                SettingsTab::Layout,
            ],
            Self::Behavior => &[
                SettingsTab::Workspace,
                SettingsTab::Updates,
                SettingsTab::Behavior,
                SettingsTab::Shortcuts,
                SettingsTab::Linter,
            ],
        }
    }
}

pub struct ConfigState {
    pub plugin_registry: PluginRegistry,
    pub settings: SettingsService,
    pub cache: Arc<dyn CacheFacade>,
    pub active_settings_tab: SettingsTab,
    pub active_settings_section: SettingsSection,
    pub settings_tree_force_open: Option<bool>,
    pub settings_save_error: Option<String>,
    pub workspace_save_error: Option<String>,
}

impl ConfigState {
    pub fn new(
        plugin_registry: PluginRegistry,
        settings: SettingsService,
        cache: Arc<dyn CacheFacade>,
    ) -> Self {
        Self {
            plugin_registry,
            settings,
            cache,
            active_settings_tab: SettingsTab::default(),
            active_settings_section: SettingsSection::default(),
            settings_tree_force_open: None,
            settings_save_error: None,
            workspace_save_error: None,
        }
    }

    pub fn try_save_settings(&mut self) -> bool {
        match self.settings.save() {
            Ok(_) => true,
            Err(e) => {
                tracing::error!("Failed to save settings: {}", e);
                self.settings_save_error = Some(e.to_string());
                false
            }
        }
    }

    pub fn poll_queued_save_error(&mut self) {
        if let Some(error) = self.settings.take_pending_settings_error() {
            tracing::error!("Queued settings save failed: {error}");
            self.settings_save_error = Some(error);
        }
        if let Some(error) = self.settings.take_pending_workspace_error() {
            tracing::error!("Queued workspace save failed: {error}");
            self.workspace_save_error = Some(error);
        }
        if self.settings_save_error.is_some() && self.settings.settings_save_succeeded() {
            self.settings_save_error = None;
        }
    }

    pub fn queued_save_pending(&self) -> bool {
        self.settings.save_pending()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_platform::SettingsService;
    use katana_platform::settings::repository::JsonFileRepository;
    use tempfile::tempdir;

    struct DummyCache;
    impl CacheFacade for DummyCache {
        fn get_memory(&self, _key: &str) -> Option<String> {
            None
        }
        fn set_memory(&self, _key: &str, _value: String) {}
        fn get_persistent(&self, _key: &str) -> Option<String> {
            None
        }
        fn set_persistent(&self, _key: &str, _value: String) -> anyhow::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_try_save_settings_success() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.json");
        let repo = Box::new(JsonFileRepository::new(file_path.clone()));
        let settings = SettingsService::new(repo);

        let mut config = ConfigState::new(PluginRegistry::new(), settings, Arc::new(DummyCache));

        config.settings_save_error = Some("old error".into());
        let success = config.try_save_settings();
        assert!(success, "try_save_settings should succeed on valid path");
        config.settings.flush_pending().unwrap();
        config.poll_queued_save_error();
        assert!(
            config.settings_save_error.is_none(),
            "error should be cleared entirely on success"
        );
        assert!(file_path.exists(), "settings.json should be created");
    }

    #[test]
    fn test_try_save_settings_failure_is_caught() {
        /* WHY: Give it a directory path instead of a file, forcing write failure */
        let dir = tempdir().unwrap();
        let repo = Box::new(JsonFileRepository::new(dir.path().to_path_buf()));
        let settings = SettingsService::new(repo);

        let mut config = ConfigState::new(PluginRegistry::new(), settings, Arc::new(DummyCache));

        let success = config.try_save_settings();
        assert!(success, "enqueue should succeed before asynchronous write");
        let _ = config.settings.flush_pending();
        config.poll_queued_save_error();
        assert!(
            config.settings_save_error.is_some(),
            "settings_save_error should be populated with the failure message"
        );
    }

    #[test]
    fn settings_success_does_not_clear_workspace_save_error() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("settings.json");
        let settings = SettingsService::new(Box::new(JsonFileRepository::new(file_path)));
        let mut config = ConfigState::new(PluginRegistry::new(), settings, Arc::new(DummyCache));

        config.workspace_save_error = Some("workspace write failed".into());
        assert!(config.try_save_settings());
        config.settings.flush_pending().unwrap();
        config.poll_queued_save_error();

        assert_eq!(
            config.workspace_save_error.as_deref(),
            Some("workspace write failed")
        );
    }
}
