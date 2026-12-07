use super::*;
use crate::app_state::AppState;
use crate::shell::{KatanaApp, UpdateInstallEvent};
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::sync::Arc;

const SECONDS_PAST_DAILY_INTERVAL: u64 = 86_401;

fn test_app() -> KatanaApp {
    let state = AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

#[test]
fn update_check_tick_respects_interval_and_last_checked() {
    let mut app = test_app();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    {
        let updates = &mut app.state.config.settings.settings_mut().updates;
        updates.interval = katana_platform::settings::UpdateInterval::Daily;
        updates.last_checked_timestamp_sec = Some(now);
    }

    app.tick_update_check(&eframe::egui::Context::default());
    assert!(!app.state.update.checking);

    app.state
        .config
        .settings
        .settings_mut()
        .updates
        .last_checked_timestamp_sec = Some(now.saturating_sub(SECONDS_PAST_DAILY_INTERVAL));
    app.tick_update_check(&eframe::egui::Context::default());
    assert!(app.state.update.checking);
}

#[test]
fn update_check_without_release_clears_result_and_finishes() {
    let mut app = test_app();
    app.state.update.checking = true;
    app.state.update.available = Some(katana_core::update::ReleaseInfo {
        tag_name: "100.0.0".to_string(),
        html_url: String::new(),
        download_url: String::new(),
        body: String::new(),
    });
    app.update_notified = true;
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(Ok(None)).unwrap();
    app.update_rx = Some(rx);

    app.poll_update_check(&eframe::egui::Context::default());

    assert!(!app.state.update.checking);
    assert!(app.update_rx.is_none());
    assert!(app.state.update.available.is_none());
    assert!(!app.update_notified);
    assert!(
        app.state
            .config
            .settings
            .settings()
            .updates
            .last_checked_timestamp_sec
            .is_some()
    );
}

#[test]
fn pending_update_check_keeps_receiver_and_checking_state() {
    let mut app = test_app();
    app.state.update.checking = true;
    let (_tx, rx) = std::sync::mpsc::channel();
    app.update_rx = Some(rx);

    app.poll_update_check(&eframe::egui::Context::default());

    assert!(app.state.update.checking);
    assert!(app.update_rx.is_some());
    assert!(
        app.state
            .config
            .settings
            .settings()
            .updates
            .last_checked_timestamp_sec
            .is_none()
    );
}

#[test]
fn update_install_completion_keeps_pending_relaunch() {
    let mut app = test_app();
    app.state.update.checking = true;
    let temp_dir = tempfile::tempdir().unwrap();
    let preparation = katana_core::update::UpdatePreparation {
        script_path: temp_dir.path().join("relauncher"),
        app_bundle_path: temp_dir.path().join("application"),
        temp_dir,
    };
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(UpdateInstallEvent::Finished(Ok(preparation)))
        .unwrap();
    app.update_install_rx = Some(rx);

    app.poll_update_install(&eframe::egui::Context::default());

    assert!(!app.state.update.checking);
    assert_eq!(
        app.state.update.phase,
        Some(crate::app_state::UpdatePhase::ReadyToRelaunch)
    );
    assert!(app.pending_relaunch.is_some());
    assert!(app.update_install_rx.is_none());
    assert!(app.show_update_dialog);
}
