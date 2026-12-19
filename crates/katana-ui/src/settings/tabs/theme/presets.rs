/* WHY: Isolated theme preset selection logic to manage modularity and maintain strict line limits for UI components. */

use super::super::types::*;
use crate::settings::*;
use crate::theme_bridge;
use katana_platform::theme::{ThemeMode, ThemePreset};

impl ThemeTabOps {
    pub(crate) fn render_theme_preset_selector(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        is_advanced_open: &mut bool,
    ) {
        super::preset_controls::ThemePresetControlsOps::render(ui, state, is_advanced_open);
        ui.add_space(SUBSECTION_SPACING);

        SettingsOps::section_header(ui, &crate::i18n::I18nOps::get().settings.theme.preset);
        let show_more_id = ui.id().with("show_more_themes");
        let mut show_more = ui.data_mut(|d| d.get_temp::<bool>(show_more_id).unwrap_or(false));
        let all_presets = ThemePreset::builtins();
        Self::render_preset_sections(ui, state, &all_presets, show_more);
        super::custom::CustomThemeOps::render_custom_theme_list(ui, state);
        Self::render_more_toggle(ui, &mut show_more, show_more_id);
    }

    fn render_preset_sections(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        all_presets: &[ThemePreset],
        show_more: bool,
    ) {
        Self::render_preset_mode(ui, state, all_presets, ThemeMode::Dark, show_more);
        ui.add_space(SECTION_SPACING);
        Self::render_preset_mode(ui, state, all_presets, ThemeMode::Light, show_more);
    }

    fn render_preset_mode(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        all_presets: &[ThemePreset],
        mode: ThemeMode,
        show_more: bool,
    ) {
        const VISIBLE_PRESET_COUNT: usize = 5;
        let messages = &crate::i18n::I18nOps::get().settings.theme;
        let label = match mode {
            ThemeMode::Dark => &messages.dark_section,
            ThemeMode::Light => &messages.light_section,
        };
        let mut presets: Vec<_> = all_presets
            .iter()
            .filter(|it| it.colors().mode == mode)
            .collect();
        ui.label(egui::RichText::new(label.clone()).weak());
        if !show_more {
            presets.truncate(VISIBLE_PRESET_COUNT);
        }
        Self::render_preset_group(ui, state, &presets);
    }

    fn render_more_toggle(ui: &mut egui::Ui, show_more: &mut bool, id: egui::Id) {
        ui.add_space(SUBSECTION_SPACING);
        let messages = &crate::i18n::I18nOps::get().settings.theme;
        let label = if *show_more {
            &messages.show_less
        } else {
            &messages.show_more
        };
        if ui.link(label).clicked() {
            *show_more = !*show_more;
            ui.data_mut(|data| data.insert_temp(id, *show_more));
        }
    }

    pub(crate) fn render_preset_group(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        presets: &[&ThemePreset],
    ) {
        let theme_settings = &state.config.settings.settings().theme;
        let has_custom_theme_selection = theme_settings.active_custom_theme.is_some()
            || theme_settings.custom_color_overrides.is_some();
        for preset in presets {
            let selected = !has_custom_theme_selection
                && state.config.settings.settings().theme.preset == **preset;
            Self::render_preset_row(ui, state, preset, selected);
        }
    }

    fn render_preset_row(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        preset: &ThemePreset,
        is_selected: bool,
    ) {
        let colors = preset.colors();
        let bg_color = theme_bridge::ThemeBridgeOps::rgb_to_color32(colors.system.background);
        let accent_color = theme_bridge::ThemeBridgeOps::rgb_to_color32(colors.system.accent);
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                Self::render_preset_swatch(ui, bg_color, accent_color);
                let fill = if is_selected {
                    ui.visuals().selection.bg_fill
                } else {
                    crate::theme_bridge::TRANSPARENT
                };
                let response = ui.add(
                    egui::Button::selectable(is_selected, preset.display_name())
                        .frame_when_inactive(true)
                        .fill(fill),
                );
                if response.clicked() && !is_selected {
                    Self::select_builtin_preset(state, preset);
                }
                Self::render_duplicate_menu(response, preset);
            })
            .show(ui);
    }

    fn render_preset_swatch(
        ui: &mut egui::Ui,
        bg_color: egui::Color32,
        accent_color: egui::Color32,
    ) {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(PRESET_SWATCH_SIZE, PRESET_SWATCH_SIZE),
            egui::Sense::hover(),
        );
        let corner = PRESET_SWATCH_SIZE / SWATCH_CORNER_DIVISOR;
        ui.painter().rect_filled(rect, corner, bg_color);
        ui.painter()
            .circle_filled(rect.center(), corner, accent_color);
    }

    fn select_builtin_preset(state: &mut crate::app_state::AppState, preset: &ThemePreset) {
        let theme = &mut state.config.settings.settings_mut().theme;
        theme.preset = *preset;
        theme.custom_color_overrides = None;
        theme.active_custom_theme = None;
        theme
            .preset_state
            .select_built_in(format!("{preset:?}"), preset.display_name());
        theme
            .preset_state
            .sync_user_preset_names(theme.custom_themes.iter().map(|item| &item.name));
        let _ = state.config.try_save_settings();
    }

    fn render_duplicate_menu(response: egui::Response, preset: &ThemePreset) {
        response.context_menu(|ui| {
            if ui
                .button(crate::i18n::I18nOps::get().settings.theme.duplicate.clone())
                .clicked()
            {
                ui.data_mut(|data| {
                    data.insert_temp(egui::Id::new("show_save_theme_modal"), true);
                    data.insert_temp(
                        egui::Id::new("custom_theme_name_input"),
                        format!("{} copy", preset.display_name()),
                    );
                    data.insert_temp(
                        egui::Id::new("duplicate_theme_colors"),
                        preset.colors().clone(),
                    );
                });
                ui.close();
            }
        });
    }
}
