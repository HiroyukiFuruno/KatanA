use super::ShortcutsTabOps;
use super::helpers::ShortcutsHelpersOps;
use super::modal_widgets;
use crate::app_state::AppState;
use crate::i18n::I18nOps;
use crate::state::command_inventory::{CommandInventory, CommandInventoryItem};
use eframe::egui;
use std::collections::HashMap;

const CAPTURE_MODAL_ID: &str = "shortcut_capture_modal";
const CAPTURE_MODAL_WIDTH: f32 = 340.0;
const CAPTURE_MODAL_BODY_SPACING_TOP: f32 = 16.0;
pub(super) const CAPTURE_MODAL_BODY_SPACING_MID: f32 = 10.0;
pub(super) const CAPTURE_MODAL_FONT_SIZE: f32 = 16.0;
const OVERLAY_OPACITY: f32 = 0.8;

impl ShortcutsTabOps {
    /* WHY: Shows the shortcut capture modal when recording is active. Rendered at Foreground order to ensure it appears above the settings panel. Keyboard events are consumed here to prevent Katana shortcuts from misfiring during recording. */
    pub(super) fn show_capture_modal(
        ui: &mut egui::Ui,
        state: &mut AppState,
        recording_id: &str,
        recording_id_salt: egui::Id,
        os_bindings: &HashMap<String, String>,
    ) {
        /* WHY: Draw a semi-transparent overlay over the entire settings area to visually block other interaction while recording is active. Use window_fill instead of hardcoded colors to conform to AST linters. */

        Self::render_capture_overlay(ui);
        let (cancel, confirm, pressed) =
            super::key_events::KeyEventsOps::capture_key_from_events(ui, cfg!(target_os = "macos"));
        let mut temp = Self::capture_temp(ui, recording_id_salt);
        if cancel {
            Self::clear_capture_state(ui, recording_id_salt);
            return;
        }
        let commands = CommandInventory::all();
        let Some(cmd) = commands.iter().find(|c| c.id == recording_id) else {
            Self::clear_capture_state(ui, recording_id_salt);
            return;
        };
        Self::store_pressed_shortcut(ui, recording_id_salt, &mut temp, pressed);
        if confirm {
            Self::confirm_capture(ui, state, cmd, &temp, recording_id_salt, os_bindings);
            return;
        }
        Self::render_capture_dialog(ui, state, cmd, &temp, recording_id_salt, os_bindings);
    }
    fn render_capture_overlay(ui: &mut egui::Ui) {
        let screen = ui.ctx().content_rect();
        ui.painter().rect_filled(
            screen,
            0.0,
            ui.visuals().window_fill().gamma_multiply(OVERLAY_OPACITY),
        );
    }

    fn capture_temp(ui: &mut egui::Ui, salt: egui::Id) -> Option<String> {
        ui.memory_mut(|mem| {
            mem.data
                .get_temp::<String>(egui::Id::new("shortcut_temp").with(salt))
        })
    }

    fn store_pressed_shortcut(
        ui: &mut egui::Ui,
        salt: egui::Id,
        temp: &mut Option<String>,
        pressed: Option<(String, egui::Modifiers)>,
    ) {
        if let Some((shortcut, _)) = pressed {
            *temp = Some(shortcut.clone());
            ui.memory_mut(|mem| {
                mem.data
                    .insert_temp(egui::Id::new("shortcut_temp").with(salt), shortcut);
                mem.data
                    .remove::<String>(egui::Id::new("shortcut_conflict"));
            });
        }
    }

    fn confirm_capture(
        ui: &mut egui::Ui,
        state: &mut AppState,
        cmd: &CommandInventoryItem,
        temp: &Option<String>,
        salt: egui::Id,
        bindings: &HashMap<String, String>,
    ) {
        if let Some(shortcut) = temp {
            ShortcutsHelpersOps::check_and_save_shortcut(ui, state, cmd, shortcut, salt, bindings);
        }
    }

    fn clear_capture_state(ui: &mut egui::Ui, salt: egui::Id) {
        ui.memory_mut(|mem| {
            mem.data.remove::<String>(salt);
            mem.data
                .remove::<String>(egui::Id::new("shortcut_temp").with(salt));
            mem.data
                .remove::<String>(egui::Id::new("shortcut_conflict"));
        });
    }

    fn render_capture_dialog(
        ui: &mut egui::Ui,
        state: &mut AppState,
        cmd: &CommandInventoryItem,
        temp: &Option<String>,
        salt: egui::Id,
        bindings: &HashMap<String, String>,
    ) {
        let i18n = I18nOps::get();
        let modal_title = (cmd.label)();

        crate::widgets::Modal::new(CAPTURE_MODAL_ID, &modal_title)
            .width(CAPTURE_MODAL_WIDTH)
            .show_body_only(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(CAPTURE_MODAL_BODY_SPACING_TOP);
                    modal_widgets::ModalWidgets::render_conflict_warning(ui);

                    Self::render_shortcut_box(ui, temp, cfg!(target_os = "macos"), i18n);
                    Self::render_capture_hint(ui, i18n);
                    modal_widgets::ModalWidgets::render_action_buttons(
                        ui, state, cmd, temp, salt, bindings, i18n,
                    );
                });
            });
    }
}
