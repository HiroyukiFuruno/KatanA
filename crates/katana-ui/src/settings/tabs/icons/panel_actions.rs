use super::IconsPanelsOps;
use eframe::egui;

type IconSettings = katana_platform::settings::types::icon::IconSettings;

impl IconsPanelsOps {
    pub(super) fn render_delete_button(
        ui: &mut egui::Ui,
        i18n: &crate::i18n::I18nMessages,
        current_pack: &str,
        settings: &mut IconSettings,
        changed: &mut bool,
    ) {
        let Some(active_preset) = settings.active_preset.clone() else {
            return;
        };
        let icon_bg = Self::delete_icon_background(ui);
        let clicked = ui
            .add(
                egui::Button::image(
                    crate::Icon::Remove.ui_image(ui, crate::icon::IconSize::Medium),
                )
                .fill(icon_bg),
            )
            .on_hover_text(&i18n.settings.theme.delete_custom)
            .clicked();
        if clicked {
            Self::delete_active_preset(settings, current_pack, &active_preset);
            *changed = true;
        }
    }

    fn delete_icon_background(ui: &egui::Ui) -> egui::Color32 {
        if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            crate::theme_bridge::ThemeBridgeOps::from_gray(crate::shell_ui::LIGHT_MODE_ICON_BG)
        }
    }

    fn delete_active_preset(settings: &mut IconSettings, current_pack: &str, active_preset: &str) {
        settings
            .custom_presets
            .retain(|preset| preset.name != active_preset);
        settings.active_preset = None;
        settings.active_overrides.clear();
        settings.preset_state.select_built_in(
            current_pack,
            super::super::preset_controls::IconPresetControlsOps::pack_label(current_pack),
        );
        settings
            .preset_state
            .sync_user_preset_names(settings.custom_presets.iter().map(|preset| &preset.name));
    }
}
