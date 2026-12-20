mod update_interval_selector;

use crate::app_action::AppAction;
use crate::state::update::UpdatePhase;
use eframe::egui;

const SECTION_SPACING: f32 = 8.0;

impl crate::settings::tabs::UpdatesTabOps {
    pub(crate) fn render_updates_tab(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
    ) -> Option<AppAction> {
        let mut pending_action = None;
        let i18n_root = crate::i18n::I18nOps::get();
        let i18n_settings = &i18n_root.settings.updates;

        ui.vertical(|ui| {
            ui.heading(&i18n_settings.section_title);
            ui.add_space(SECTION_SPACING);
            update_interval_selector::UpdateIntervalSelector::render(ui, state, i18n_settings);
            ui.add_space(SECTION_SPACING);

            let current_version = env!("CARGO_PKG_VERSION");
            crate::widgets::AlignCenter::new()
                .content(|ui| {
                    ui.label(&i18n_root.about.version);
                    ui.strong(current_version);
                })
                .show(ui);

            pending_action = Self::update_status(ui, state);
        });

        pending_action
    }
    fn update_status(ui: &mut egui::Ui, state: &crate::app_state::AppState) -> Option<AppAction> {
        let mut pending_action = None;
        let i18n_root = crate::i18n::I18nOps::get();
        let i18n_update = &i18n_root.update;
        let i18n_settings = &i18n_root.settings.updates;
        if let Some(update) = &state.update.available {
            ui.add_space(SECTION_SPACING);
            ui.label(&i18n_update.update_available);
            ui.strong(&update.tag_name);

            pending_action = Self::available_actions(ui, state);
        } else if state.update.checking {
            ui.add_space(SECTION_SPACING);
            crate::widgets::AlignCenter::new()
                .content(|ui| {
                    ui.spinner();
                    ui.label(&i18n_update.checking_for_updates);
                })
                .show(ui);
        } else {
            ui.add_space(SECTION_SPACING);
            ui.label(&i18n_update.up_to_date);
            if ui.button(&i18n_settings.check_now).clicked() {
                pending_action = Some(AppAction::CheckForUpdates);
            }
        }
        pending_action
    }
    fn available_actions(
        ui: &mut egui::Ui,
        state: &crate::app_state::AppState,
    ) -> Option<AppAction> {
        let i18n_update = &crate::i18n::I18nOps::get().update;
        ui.add_space(SECTION_SPACING);
        match &state.update.phase {
            Some(UpdatePhase::Downloading { .. }) => {
                crate::widgets::AlignCenter::new()
                    .content(|ui| {
                        ui.spinner();
                        ui.label(&i18n_update.downloading);
                    })
                    .show(ui);
                None
            }
            Some(UpdatePhase::ReadyToRelaunch) => ui
                .button(&i18n_update.install_update)
                .clicked()
                .then_some(AppAction::InstallUpdateAndRestart),
            _ => ui
                .button(&i18n_update.download_update)
                .clicked()
                .then_some(AppAction::StartUpdateDownload),
        }
    }
}
