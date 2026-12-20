use super::*;

fn setup_test_app() -> KatanaApp {
    let mut app = make_app();
    app.disable_changelog_display_for_test();
    app.old_app_version = None;
    app.resource_receipt = None;
    app
}
#[test]
fn test_toggle_about_action() {
    let mut app = setup_test_app();
    assert!(!app.presentation.show_about);

    app.process_action(&egui::Context::default(), AppAction::ToggleAbout);
    assert!(app.presentation.show_about);

    app.process_action(&egui::Context::default(), AppAction::ToggleAbout);
    assert!(!app.presentation.show_about);
}

#[test]
fn test_check_for_updates_manual_trigger() {
    let mut app = setup_test_app();
    app.state.update.checking = true;
    app.start_update_check(true);
    assert!(app.show_update_dialog);
}

#[test]
fn test_check_for_updates_action() {
    let mut app = setup_test_app();
    assert!(!app.show_update_dialog);
    assert!(!app.state.update.checking);

    app.process_action(&egui::Context::default(), AppAction::CheckForUpdates);

    assert!(app.show_update_dialog);
    assert!(app.state.update.checking);

    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(Ok(Some(katana_core::update::ReleaseInfo {
        tag_name: "100.0.0".to_string(),
        html_url: "".to_string(),
        download_url: "".to_string(),
        body: "".to_string(),
    })))
    .unwrap();
    app.update_rx = Some(rx);

    let ctx = eframe::egui::Context::default();
    app.poll_update_check(&ctx);

    assert!(app.state.update.available.is_some());
    assert_eq!(
        app.state.update.available.as_ref().unwrap().tag_name,
        "100.0.0"
    );
    assert!(app.update_rx.is_none());
    assert!(app.update_notified);
}

#[test]
fn test_update_check_error_action() {
    let mut app = setup_test_app();
    app.state.update.checking = true;
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(Err(
        katana_core::update::CheckUpdateError::NetworkUnreachable,
    ))
    .unwrap();
    app.update_rx = Some(rx);

    let ctx = eframe::egui::Context::default();
    app.poll_update_check(&ctx);

    assert_eq!(
        app.state.update.check_error.unwrap(),
        katana_core::update::CheckUpdateError::NetworkUnreachable
    );
    assert!(app.update_rx.is_none());
}

#[test]
fn test_update_install_storage_failure_is_not_check_failure() {
    let mut app = setup_test_app();
    app.state.update.checking = true;
    app.state.update.phase = Some(crate::app_state::UpdatePhase::Installing { progress: 0.5 });
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(UpdateInstallEvent::Finished(Err(
        katana_core::update::CheckUpdateError::StorageFull,
    )))
    .unwrap();
    app.update_install_rx = Some(rx);
    app.poll_update_install(&egui::Context::default());
    assert_eq!(
        app.state.update.install_error,
        Some(katana_core::update::CheckUpdateError::StorageFull)
    );
    assert!(app.state.update.check_error.is_none());
    assert!(app.state.update.phase.is_none());
    assert!(!app.state.update.checking);
    assert!(app.show_update_dialog);
    assert!(app.update_install_rx.is_none());
    assert!(app.pending_relaunch.is_none());
}

#[test]
fn test_update_check_channel_closed() {
    let mut app = setup_test_app();
    app.state.update.checking = true;
    let (tx, rx) = std::sync::mpsc::channel::<
        Result<Option<katana_core::update::ReleaseInfo>, katana_core::update::CheckUpdateError>,
    >();
    /* WHY: cause Err(RecvError) or Disconnected */
    drop(tx);
    app.update_rx = Some(rx);

    let ctx = eframe::egui::Context::default();
    app.poll_update_check(&ctx);

    assert!(!app.state.update.checking);
    assert!(app.update_rx.is_none());
}

#[test]
fn test_background_update_check_shows_dialog_only_once() {
    let mut app = setup_test_app();
    app.start_update_check(false);
    /* WHY: should be hidden during check */
    assert!(!app.show_update_dialog);
    assert!(!app.update_notified);

    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(Ok(Some(katana_core::update::ReleaseInfo {
        tag_name: "100.0.0".to_string(),
        html_url: "".to_string(),
        download_url: "".to_string(),
        body: "".to_string(),
    })))
    .unwrap();
    app.update_rx = Some(rx);

    let ctx = eframe::egui::Context::default();
    app.poll_update_check(&ctx);

    assert!(app.show_update_dialog);
    assert!(app.update_notified);
}
