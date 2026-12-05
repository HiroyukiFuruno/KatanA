/* WHY: Platform settings service. */
use super::super::save_worker::SaveWorker;
use super::defaults::{AUTO_LANGUAGE_CODE, SettingsDefaultOps};
use super::repository::{InMemoryRepository, SettingsRepository};
use super::types::{AppSettings, SettingsLoadOrigin};
use std::collections::HashMap;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

static NEXT_SERVICE_ID: AtomicU64 = AtomicU64::new(1);

#[path = "persistence.rs"]
mod persistence;

pub struct SettingsService {
    settings: AppSettings,
    repository: Arc<dyn SettingsRepository>,
    save_queue: Arc<SaveWorker>,
    workspace_cache: Arc<Mutex<HashMap<String, String>>>,
    settings_enqueue_failed: Arc<Mutex<Option<u64>>>,
    settings_enqueue_generation: Arc<AtomicU64>,
    workspace_enqueue_failed: Arc<Mutex<HashMap<String, u64>>>,
    workspace_enqueue_generation: Arc<AtomicU64>,
    queue_prefix: String,
    is_first_launch: bool,
}

impl SettingsService {
    pub fn new(repository: Box<dyn SettingsRepository>) -> Self {
        Self::with_save_worker(
            repository,
            Arc::new(SaveWorker::new("katana-settings-save-worker")),
        )
    }

    pub fn with_save_worker(
        repository: Box<dyn SettingsRepository>,
        save_queue: Arc<SaveWorker>,
    ) -> Self {
        let is_first_launch = repository.load_origin() == SettingsLoadOrigin::FirstLaunch;
        let settings = repository.load();
        let repository: Arc<dyn SettingsRepository> = repository.into();
        Self {
            settings,
            repository,
            save_queue,
            workspace_cache: Arc::new(Mutex::new(HashMap::new())),
            settings_enqueue_failed: Arc::new(Mutex::new(None)),
            settings_enqueue_generation: Arc::new(AtomicU64::new(0)),
            workspace_enqueue_failed: Arc::new(Mutex::new(HashMap::new())),
            workspace_enqueue_generation: Arc::new(AtomicU64::new(0)),
            queue_prefix: format!(
                "settings:{}/",
                NEXT_SERVICE_ID.fetch_add(1, Ordering::Relaxed)
            ),
            is_first_launch,
        }
    }

    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }
    pub fn settings_mut(&mut self) -> &mut AppSettings {
        &mut self.settings
    }

    pub fn apply_os_default_theme(&mut self) {
        if !self.is_first_launch {
            return;
        }
        let preset = SettingsDefaultOps::select_initial_preset();
        self.settings.theme.preset = preset;
        self.settings.theme.theme = preset.colors().mode.to_theme_string();
    }

    pub fn apply_os_default_language(&mut self) {
        if self.is_first_launch {
            self.settings.language = SettingsDefaultOps::default_language();
        }
    }

    pub fn resolve_effective_language(&self, detector: impl FnOnce() -> Option<String>) -> String {
        let saved = self.settings.language.trim();
        if !Self::is_auto_language(saved) {
            return saved.to_string();
        }
        detector()
            .map(|locale| crate::OsLocaleOps::resolve_locale_to_lang(&locale))
            .unwrap_or_else(SettingsDefaultOps::fallback_language)
    }

    fn is_auto_language(language: &str) -> bool {
        language.is_empty() || language == AUTO_LANGUAGE_CODE
    }
}

impl Default for SettingsService {
    fn default() -> Self {
        Self::new(Box::new(InMemoryRepository))
    }
}

impl Drop for SettingsService {
    fn drop(&mut self) {
        let _ = self.save_queue.flush_for(&self.queue_prefix);
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
