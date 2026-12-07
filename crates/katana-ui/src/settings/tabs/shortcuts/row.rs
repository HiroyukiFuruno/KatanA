use super::ShortcutsTabOps;
use crate::app_state::AppState;
use crate::i18n::I18nOps;
use crate::icon::{Icon, IconSize};
use crate::state::command_inventory::CommandInventoryItem;
use eframe::egui;
use std::collections::HashMap;

const RECORDING_ICON_SIZE: f32 = 10.0;
const RECORDING_ICON: &str = "⏺";

/// Row column widths
/// Layout: [Label(fixed) | Shortcut(fixed) | Actions(fill, right-aligned to panel edge)]
pub(super) const ROW_LABEL_WIDTH: f32 = 420.0;
pub(super) const ROW_SHORTCUT_WIDTH: f32 = 180.0;
pub(super) const ROW_ACTIONS_WIDTH: f32 = 64.0;
pub(super) const ROW_H: f32 = 28.0;

impl ShortcutsTabOps {
    /* WHY: Renders one row natively via TableRow, keeping exact columns.
    - Col 1 (Label):    Fixed ROW_LABEL_WIDTH
    - Col 2 (Shortcut): Fixed ROW_SHORTCUT_WIDTH
    - Col 3 (Buttons):  Fills remaining space, right-aligned */
    pub(super) fn render_command_row(
        row: &mut egui_extras::TableRow<'_, '_>,
        state: &mut AppState,
        cmd: &CommandInventoryItem,
        recording_id: &str,
        recording_id_salt: egui::Id,
        os_bindings: &HashMap<String, String>,
    ) {
        let is_recording = recording_id == cmd.id;
        let has_custom = os_bindings.contains_key(cmd.id);

        row.col(|ui| {
            ui.add(egui::Label::new((cmd.label)()).truncate());
        });
        Self::render_shortcut_cell(row, cmd, is_recording, os_bindings);
        Self::render_action_cell(row, state, cmd, recording_id_salt, is_recording, has_custom);
    }

    fn render_shortcut_cell(
        row: &mut egui_extras::TableRow<'_, '_>,
        cmd: &CommandInventoryItem,
        is_recording: bool,
        os_bindings: &HashMap<String, String>,
    ) {
        row.col(|ui| {
            if is_recording {
                let accent = ui.visuals().selection.bg_fill;
                ui.label(
                    egui::RichText::new(RECORDING_ICON)
                        .color(accent)
                        .size(RECORDING_ICON_SIZE),
                );
                return;
            }
            let shortcut = os_bindings
                .get(cmd.id)
                .cloned()
                .unwrap_or_else(|| cmd.default_shortcuts.join(", "));
            let i18n = I18nOps::get();
            if shortcut.is_empty() {
                ui.label(egui::RichText::new(&i18n.settings.shortcuts.none).weak());
            } else {
                crate::widgets::ShortcutWidget::new(&shortcut).ui(ui);
            }
        });
    }

    fn render_action_cell(
        row: &mut egui_extras::TableRow<'_, '_>,
        state: &mut AppState,
        cmd: &CommandInventoryItem,
        recording_id_salt: egui::Id,
        is_recording: bool,
        has_custom: bool,
    ) {
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                const RIGHT_MARGIN: f32 = 4.0;
                ui.add_space(RIGHT_MARGIN);
                ui.spacing_mut().item_spacing.x = 2.0;
                let edit = ui.add(Icon::Edit.selected_button(ui, IconSize::Small, is_recording));
                if edit.clicked() {
                    ui.memory_mut(|mem| {
                        if is_recording {
                            mem.data.remove::<String>(recording_id_salt);
                        } else {
                            mem.data.insert_temp(recording_id_salt, cmd.id.to_string());
                        }
                    });
                }
                if has_custom && ui.add(Icon::Remove.button(ui, IconSize::Small)).clicked() {
                    Self::remove_custom_shortcut(state, cmd.id);
                }
            });
        });
    }

    fn remove_custom_shortcut(state: &mut AppState, command_id: &str) {
        let settings = state.config.settings.settings_mut();
        let map = match std::env::consts::OS {
            "macos" => &mut settings.shortcuts.macos,
            "windows" => &mut settings.shortcuts.windows,
            _ => &mut settings.shortcuts.linux,
        };
        map.remove(command_id);
        state.config.try_save_settings();
    }
}
