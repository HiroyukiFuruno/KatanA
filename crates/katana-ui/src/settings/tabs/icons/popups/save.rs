use eframe::egui;

pub(super) fn render_buttons(
    ui: &mut egui::Ui,
    state: &mut crate::app_state::AppState,
    preset_name: &str,
    close_dialog: &mut bool,
) {
    let i18n = crate::i18n::I18nOps::get();
    if ui.button(&i18n.action.cancel).clicked() {
        *close_dialog = true;
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if ui.button(&i18n.action.save).clicked() && !preset_name.is_empty() {
            save_preset(state, preset_name);
            *close_dialog = true;
        }
    });
}

fn save_preset(state: &mut crate::app_state::AppState, preset_name: &str) {
    let mut icon_settings = state.config.settings.settings().icon.clone();
    if let Some(existing) = icon_settings
        .custom_presets
        .iter_mut()
        .find(|preset| preset.name == preset_name)
    {
        existing.overrides = icon_settings.active_overrides.clone();
    } else {
        icon_settings
            .custom_presets
            .push(katana_platform::settings::types::icon::IconPreset {
                name: preset_name.to_string(),
                overrides: icon_settings.active_overrides.clone(),
            });
    }
    icon_settings.active_preset = Some(preset_name.to_string());
    icon_settings.preset_state.select_user(preset_name);
    icon_settings.preset_state.sync_user_preset_names(
        icon_settings
            .custom_presets
            .iter()
            .map(|preset| &preset.name),
    );
    state.config.settings.settings_mut().icon = icon_settings;
    let _ = state.config.try_save_settings();
}
