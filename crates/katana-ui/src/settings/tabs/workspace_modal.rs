use crate::settings::types::SUBSECTION_SPACING;

pub(crate) struct WorkspaceModalOps;

impl WorkspaceModalOps {
    pub(crate) fn render_no_extension_warning_modal(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        let modal_id = egui::Id::new("show_no_extension_warning");
        let show_modal = ui.data(|d| d.get_temp::<bool>(modal_id).unwrap_or(false));
        if show_modal {
            let (close, confirm) = Self::prompt(ui, workspace_msgs);
            let should_close = close || ui.input(|i| i.key_pressed(egui::Key::Escape));
            if confirm {
                Self::enable_extensionless_files(state);
            }
            if should_close {
                ui.data_mut(|d| d.insert_temp(modal_id, false));
            }
        }
    }
    fn enable_extensionless_files(state: &mut crate::app_state::AppState) {
        let extensions = &mut state
            .config
            .settings
            .settings_mut()
            .workspace
            .visible_extensions;
        if !extensions.iter().any(String::is_empty) {
            extensions.push(String::new());
            let _ = state.config.try_save_settings();
        }
    }
    fn prompt(
        ui: &mut egui::Ui,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) -> (bool, bool) {
        let mut close = false;
        let mut confirm = false;
        egui::Window::new(&workspace_msgs.no_extension_warning_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.label(&workspace_msgs.no_extension_warning);
                ui.add_space(SUBSECTION_SPACING);
                crate::widgets::AlignCenter::new()
                    .shrink_to_fit(true)
                    .content(|ui| {
                        let action = &crate::i18n::I18nOps::get().action;
                        close = ui.button(&action.cancel).clicked();
                        confirm = ui.button(&action.confirm).clicked();
                    })
                    .show(ui);
            });
        (close || confirm, confirm)
    }
}
