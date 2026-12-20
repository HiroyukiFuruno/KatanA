use super::ShortcutsTabOps;
use crate::app_state::AppState;
use crate::i18n::I18nOps;
use crate::state::command_inventory::types::CommandGroup;
use eframe::egui;

pub mod capture;
mod capture_view;
pub mod group;
pub mod helpers;
pub mod key_events;
pub mod modal_widgets;
pub mod row;
const SEARCH_FILTER_ID: &str = "shortcut_search_filter";

impl ShortcutsTabOps {
    pub(crate) fn render_shortcuts_tab(ui: &mut egui::Ui, state: &mut AppState) {
        let os_bindings = Self::current_os_bindings(state);
        let recording_id_salt = egui::Id::new("recording_shortcut_id");
        let recording_id = Self::recording_id(ui, recording_id_salt);

        /* WHY: If recording is active, show the capture modal and filter out key events.
        The modal renders at Foreground order to appear above the settings panel. */
        if !recording_id.is_empty() {
            Self::show_capture_modal(ui, state, &recording_id, recording_id_salt, &os_bindings);
        }

        modal_widgets::ModalWidgets::render_conflict_warning(ui);

        let (search_query, force_open) = Self::render_search_controls(ui);
        Self::render_shortcut_groups(
            ui,
            state,
            &search_query,
            &recording_id,
            recording_id_salt,
            &os_bindings,
            force_open,
        );
        Self::render_restore_defaults(ui, state);
    }

    fn current_os_bindings(state: &AppState) -> std::collections::HashMap<String, String> {
        state
            .config
            .settings
            .settings()
            .shortcuts
            .current_os_bindings()
            .clone()
    }

    fn recording_id(ui: &egui::Ui, salt: egui::Id) -> String {
        ui.memory(|mem| mem.data.get_temp::<String>(salt).unwrap_or_default())
    }

    fn render_search_controls(ui: &mut egui::Ui) -> (String, Option<bool>) {
        let mut query = ui.memory(|mem| {
            mem.data
                .get_temp::<String>(egui::Id::new(SEARCH_FILTER_ID))
                .unwrap_or_default()
        });
        let force_open = Self::render_expand_buttons(ui);
        ui.add_space(crate::settings::SECTION_SPACING);
        let i18n = I18nOps::get();
        let response = crate::widgets::SearchBar::simple(&mut query)
            .hint_text(&i18n.settings.shortcuts.search_placeholder)
            .show_search_icon(true)
            .id_source(SEARCH_FILTER_ID)
            .show(ui);
        if response.changed() {
            ui.memory_mut(|mem| {
                mem.data
                    .insert_temp(egui::Id::new(SEARCH_FILTER_ID), query.clone())
            });
        }
        ui.add_space(crate::settings::SECTION_SPACING);
        (query, force_open)
    }

    fn render_expand_buttons(ui: &mut egui::Ui) -> Option<bool> {
        let mut force_open = None;
        crate::widgets::AlignCenter::new()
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
        force_open
    }

    fn render_shortcut_groups(
        ui: &mut egui::Ui,
        state: &mut AppState,
        search_query: &str,
        recording_id: &str,
        recording_id_salt: egui::Id,
        os_bindings: &std::collections::HashMap<String, String>,
        force_open: Option<bool>,
    ) {
        let groups = [
            CommandGroup::App,
            CommandGroup::File,
            CommandGroup::Edit,
            CommandGroup::View,
            CommandGroup::Behavior,
            CommandGroup::Help,
        ];
        let accordion_line = state
            .config
            .settings
            .settings()
            .layout
            .accordion_vertical_line;
        let search_lower = search_query.to_lowercase();
        for group in groups {
            Self::render_group(
                ui,
                state,
                group,
                &search_lower,
                recording_id,
                recording_id_salt,
                os_bindings,
                accordion_line,
                force_open,
            );
        }
    }

    fn render_restore_defaults(ui: &mut egui::Ui, state: &mut AppState) {
        let i18n = I18nOps::get();
        if ui
            .button(&i18n.settings.shortcuts.restore_defaults)
            .clicked()
        {
            let s = state.config.settings.settings_mut();
            s.shortcuts.macos.clear();
            s.shortcuts.linux.clear();
            s.shortcuts.windows.clear();
            state.config.try_save_settings();
        }
    }
}
