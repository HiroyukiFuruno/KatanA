use super::*;
use crate::app::action::ActionOps;
use crate::app::document::DocumentOps;
use crate::app::workspace::WorkspaceOps;
use crate::shell_logic::ShellLogicOps;
use crate::state::ViewMode;
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

static HEADLESS_ENV_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn make_app() -> KatanaApp {
    let mut state = AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

pub(super) fn make_temp_workspace() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("test.md"), "# Test").unwrap();
    dir
}

pub(super) fn wait_for_explorer(app: &mut KatanaApp) {
    let ctx = egui::Context::default();
    for _ in 0..100 {
        app.poll_explorer_load(&ctx);
        if app.explorer_rx.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

struct HeadlessEnvGuard;

impl HeadlessEnvGuard {
    fn new() -> Self {
        unsafe { std::env::set_var("KATANA_HEADLESS", "1") };
        Self
    }
}

impl Drop for HeadlessEnvGuard {
    fn drop(&mut self) {
        unsafe { std::env::remove_var("KATANA_HEADLESS") };
    }
}

mod actions;
mod blocked_save;
mod documents;
mod explorer;
mod image_fixture;
mod image_refresh;
mod panels;
mod slideshow;
use image_fixture::*;
#[test]
fn clear_all_caches_resets_active_and_inactive_png_loaders() {
    const ISOLATED: &str = "KATANA_CLEAR_CACHE_TEST_ISOLATED";
    if std::env::var_os(ISOLATED).is_none() {
        let isolated = tempfile::tempdir().expect("isolated cache environment");
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "shell::tests::clear_all_caches_resets_active_and_inactive_png_loaders",
                "--exact",
            ])
            .env(ISOLATED, "1")
            .env("KATANA_CONFIG_DIR", isolated.path())
            .env("TMPDIR", isolated.path())
            .env("TEMP", isolated.path())
            .env("TMP", isolated.path())
            .status()
            .expect("run isolated cache test");
        assert!(status.success());
        return;
    }
    let _headless_lock = HEADLESS_ENV_LOCK.lock().expect("headless env lock");
    let _headless = HeadlessEnvGuard::new();
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    image_refresh::verify_both_loaders();
}
#[test]
fn process_action_change_language_sets_language() {
    if run_language_change_test_in_child(
        "shell::tests::process_action_change_language_sets_language",
        "KATANA_LANGUAGE_CHANGE_TEST_ISOLATED",
    ) {
        return;
    }
    let mut app = make_app();
    app.process_action(
        &egui::Context::default(),
        AppAction::ChangeLanguage("ja".to_string()),
    );
    assert_eq!(crate::i18n::I18nOps::get_language(), "ja");
}
