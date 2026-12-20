use crate::settings::tabs::icons::table;
use crate::widgets::AlignCenter;
use eframe::egui;

const PADDING: f32 = 8.0;
type IconSettings = katana_platform::settings::types::icon::IconSettings;

#[path = "panel_actions.rs"]
mod panel_actions;

/* WHY: Renders the advanced settings panel as a full-height view. */
pub(crate) struct IconsPanelsOps;

impl IconsPanelsOps {
    /// Renders the advanced settings as a full-height view; closed panels are a no-op.
    pub(crate) fn render_panels(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        i18n: &crate::i18n::I18nMessages,
        is_open: &mut bool,
        current_pack: &str,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
    ) {
        if !*is_open {
            return;
        }
        Self::render_header(ui, i18n, is_open);
        Self::render_scroll_body(
            ui,
            state,
            i18n,
            current_pack,
            icon_settings,
            settings_changed,
        );
    }

    fn render_header(ui: &mut egui::Ui, i18n: &crate::i18n::I18nMessages, is_open: &mut bool) {
        AlignCenter::new()
            .left(|ui| ui.heading(&i18n.common.advanced_settings))
            .right(|ui| {
                if ui
                    .button(&i18n.common.close)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    *is_open = false;
                }
                ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
            })
            .show(ui);
        ui.separator();
    }

    fn render_expand_controls(ui: &mut egui::Ui) -> Option<bool> {
        let mut force_open = None;
        AlignCenter::new()
            .left(|ui| {
                let common = &crate::i18n::I18nOps::get().common;
                if ui.button(&common.expand_all).clicked() {
                    force_open = Some(true);
                }
                if ui.button(&common.collapse_all).clicked() {
                    force_open = Some(false);
                }
                ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
            })
            .show(ui);
        ui.add_space(PADDING);
        force_open
    }

    fn render_search(ui: &mut egui::Ui, i18n: &crate::i18n::I18nMessages) -> String {
        let mut query = ui.memory(|mem| {
            mem.data
                .get_temp::<String>(egui::Id::new("icon_advanced_search_filter"))
                .unwrap_or_default()
        });
        let response = crate::widgets::SearchBar::simple(&mut query)
            .hint_text(&i18n.settings.icons.search_placeholder)
            .show_search_icon(true)
            .id_source("icon_advanced_search_filter")
            .show(ui);
        if response.changed() {
            ui.memory_mut(|mem| {
                mem.data
                    .insert_temp(egui::Id::new("icon_advanced_search_filter"), query.clone())
            });
        }
        query
    }

    fn render_scroll_body(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        i18n: &crate::i18n::I18nMessages,
        current_pack: &str,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
    ) {
        let force_open = Self::render_expand_controls(ui);
        let search_query = Self::render_search(ui, i18n);
        egui::ScrollArea::vertical()
            .id_salt("icon_advanced_scroll")
            .auto_shrink(false)
            .show(ui, |ui| {
                table::IconsTableOps::render(
                    ui,
                    state,
                    i18n,
                    icon_settings,
                    settings_changed,
                    force_open,
                    &search_query,
                );
                ui.add_space(PADDING);
                ui.separator();
                ui.add_space(PADDING);
                Self::render_actions(ui, i18n, current_pack, icon_settings, settings_changed);
            });
    }

    fn render_actions(
        ui: &mut egui::Ui,
        i18n: &crate::i18n::I18nMessages,
        current_pack: &str,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
    ) {
        AlignCenter::new()
            .right(|ui| {
                Self::render_save_button(ui, i18n);
                Self::render_revert_button(ui, i18n, current_pack, icon_settings, settings_changed);
                Self::render_delete_button(ui, i18n, current_pack, icon_settings, settings_changed);
                ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
            })
            .show(ui);
    }

    fn render_save_button(ui: &mut egui::Ui, i18n: &crate::i18n::I18nMessages) {
        if ui.button(&i18n.settings.icons.save_preset).clicked() {
            ui.data_mut(|data| {
                data.insert_temp::<bool>(egui::Id::new("katana_icon_saving_preset"), true)
            });
        }
    }

    fn render_revert_button(
        ui: &mut egui::Ui,
        i18n: &crate::i18n::I18nMessages,
        current_pack: &str,
        settings: &mut IconSettings,
        changed: &mut bool,
    ) {
        if !settings.active_overrides.is_empty()
            && ui.button(&i18n.settings.icons.revert_default).clicked()
        {
            settings.active_overrides.clear();
            settings.active_preset = None;
            settings.preset_state.select_built_in(
                current_pack,
                super::preset_controls::IconPresetControlsOps::pack_label(current_pack),
            );
            settings
                .preset_state
                .sync_user_preset_names(settings.custom_presets.iter().map(|preset| &preset.name));
            *changed = true;
        }
    }
}
