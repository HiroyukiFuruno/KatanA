/* WHY: Encapsulated theme editor state transitions and persistence logic to ensure predictable data flow. */

use crate::settings::*;

pub struct ThemeEditorOperationsOps;

impl ThemeEditorOperationsOps {
    pub(crate) fn render_save_reset_buttons(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
    ) {
        let theme = &state.config.settings.settings().theme;
        let active_custom = theme.active_custom_theme.clone();
        let show_reset = theme.custom_color_overrides.is_some();
        let can_save = theme.custom_themes.len() < katana_platform::settings::MAX_CUSTOM_THEMES;
        ui.with_layout(
            egui::Layout::top_down_justified(egui::Align::Center),
            |ui| {
                let messages = &crate::i18n::I18nOps::get().settings.theme;
                ui.add_enabled_ui(can_save, |ui| {
                    if ui.button(&messages.save_custom_theme).clicked() {
                        Self::begin_save(ui, active_custom.as_deref());
                    }
                });
                if show_reset {
                    ui.add_space(SUBSECTION_SPACING);
                    if ui.button(&messages.reset_custom).clicked() {
                        reset_custom_theme(state, active_custom.as_deref());
                        let _ = state.config.try_save_settings();
                    }
                }
            },
        );
    }
    fn begin_save(ui: &mut egui::Ui, active_custom: Option<&str>) {
        let name = active_custom
            .map(|name| format!("{name} copy"))
            .unwrap_or_default();
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("show_save_theme_modal"), true);
            d.insert_temp(egui::Id::new("custom_theme_name_input"), name);
        });
    }
}
fn reset_custom_theme(state: &mut crate::app_state::AppState, active_custom: Option<&str>) {
    let theme = &mut state.config.settings.settings_mut().theme;
    if let Some(name) = active_custom
        && let Some(saved) = theme.custom_themes.iter().find(|t| t.name == name)
    {
        theme.custom_color_overrides = Some(saved.colors.clone());
        theme.preset_state.select_user(name);
        theme
            .preset_state
            .sync_user_preset_names(theme.custom_themes.iter().map(|preset| &preset.name));
    } else {
        theme.custom_color_overrides = None;
        theme.active_custom_theme = None;
        select_current_built_in_theme(state);
    }
}
fn select_current_built_in_theme(state: &mut crate::app_state::AppState) {
    let theme = &mut state.config.settings.settings_mut().theme;
    let preset = theme.preset;
    theme
        .preset_state
        .select_built_in(format!("{preset:?}"), preset.display_name());
    theme
        .preset_state
        .sync_user_preset_names(theme.custom_themes.iter().map(|preset| &preset.name));
}
