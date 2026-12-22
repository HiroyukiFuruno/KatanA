#![allow(clippy::module_inception)]
#![allow(deprecated)]

use std::sync::MutexGuard;

#[path = "integration/app/state.rs"]
mod app_state;
#[path = "integration/search/command_palette.rs"]
mod command_palette;
#[path = "integration/editor/navigation.rs"]
mod editor_navigation;
#[path = "integration/editor/ui.rs"]
mod editor_ui;
#[path = "integration/settings/font_bridge.rs"]
mod font_bridge;
#[path = "integration/settings/font_realtime.rs"]
mod font_realtime;
#[path = "integration/foreground_surface_isolation.rs"]
mod foreground_surface_isolation;
#[path = "integration/settings/i18n.rs"]
mod i18n;
#[path = "integration/native_clipboard_paste.rs"]
mod native_clipboard_paste;
#[path = "integration/office_worker.rs"]
mod office_worker;

pub static SERIAL_TEST_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn get_serial_test_mutex() -> &'static std::sync::Mutex<()> {
    &SERIAL_TEST_MUTEX
}

pub fn lock_serial_test_mutex() -> MutexGuard<'static, ()> {
    get_serial_test_mutex()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub struct IntegrationUiOps;

impl IntegrationUiOps {
    pub fn run(
        context: &eframe::egui::Context,
        input: eframe::egui::RawInput,
        render: impl FnMut(&mut eframe::egui::Ui),
    ) -> eframe::egui::FullOutput {
        let mut output = context.run_ui(input, render);
        output.textures_delta.clear();
        output
    }
}

pub mod integration {
    pub use super::get_serial_test_mutex;
    pub use super::lock_serial_test_mutex;
    #[path = "harness_utils.rs"]
    pub mod harness_utils;
    #[path = "test_helpers.rs"]
    pub mod test_helpers;
}

#[path = "integration/editor/lint_fix_review_button.rs"]
mod editor_lint_fix_review_button;
#[path = "integration/overlap_checker.rs"]
mod overlap_checker;
#[path = "integration/preview_pane/mod.rs"]
mod preview_pane;
#[path = "integration/search/bar.rs"]
mod search_bar_test;
#[path = "integration/settings/ui.rs"]
mod settings_window;
#[path = "integration/shell_logic.rs"]
mod shell_logic;
#[path = "integration/tabs/tab_bar_visual_contract.rs"]
mod tab_bar_visual_contract;
#[path = "integration/tabs/tab_bar_visual_helpers.rs"]
mod tab_bar_visual_helpers;
#[path = "integration/settings/theme.rs"]
mod theme;
#[path = "integration/settings/theme_bridge.rs"]
mod theme_bridge;

#[path = "integration/workspace/header_actions.rs"]
mod workspace_header_actions;

#[test]
fn frame_harness_disables_background_update_requests_before_first_paint() {
    let mut harness = integration::harness_utils::setup_harness();
    harness.step();
    let state = harness.state().app_state_for_test();
    let updates = &state.config.settings.settings().updates;
    assert!(
        !state.update.checking,
        "unexpected background update request"
    );
    assert_eq!(updates.last_checked_timestamp_sec, None);
    assert!(updates.interval.as_duration().is_none());
}
