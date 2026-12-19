use crate::app_state::AppState;
use crate::i18n::I18nOps;
use crate::state::command_inventory::{CommandInventory, CommandInventoryItem};
use eframe::egui;
use std::collections::HashMap;

pub struct ShortcutsHelpersOps;

impl ShortcutsHelpersOps {
    /* WHY: Saves a new shortcut after verifying if it causes a conflict */
    pub(crate) fn check_and_save_shortcut(
        ui: &mut egui::Ui,
        state: &mut AppState,
        cmd: &CommandInventoryItem,
        new_shortcut: &str,
        recording_id_salt: egui::Id,
        os_bindings: &HashMap<String, String>,
    ) {
        if let Some(other) = Self::conflict(cmd, new_shortcut, os_bindings) {
            let msg = I18nOps::get()
                .settings
                .shortcuts
                .conflict_warning
                .replace("{command}", &(other.label)());
            ui.memory_mut(|mem| {
                mem.data
                    .insert_temp(egui::Id::new("shortcut_conflict"), msg)
            });
            return;
        }
        ui.memory_mut(|mem| {
            mem.data
                .remove::<String>(egui::Id::new("shortcut_conflict"))
        });
        Self::save_binding(state, cmd, new_shortcut);
        ui.memory_mut(|mem| {
            mem.data.remove::<String>(recording_id_salt);
            mem.data
                .remove::<String>(egui::Id::new("shortcut_temp").with(recording_id_salt));
        });
    }

    fn save_binding(state: &mut AppState, cmd: &CommandInventoryItem, new_shortcut: &str) {
        let s = state.config.settings.settings_mut();
        let map = match std::env::consts::OS {
            "macos" => &mut s.shortcuts.macos,
            "windows" => &mut s.shortcuts.windows,
            _ => &mut s.shortcuts.linux,
        };
        map.insert(cmd.id.to_string(), new_shortcut.to_string());
        state.config.try_save_settings();
    }
    fn conflict(
        cmd: &CommandInventoryItem,
        shortcut: &str,
        bindings: &HashMap<String, String>,
    ) -> Option<CommandInventoryItem> {
        let target = shortcut.to_lowercase();
        CommandInventory::all().into_iter().find(|other| {
            if other.id == cmd.id {
                return false;
            }
            if let Some(custom) = bindings.get(other.id) {
                return custom.to_lowercase() == target;
            }
            other
                .default_shortcuts
                .iter()
                .any(|binding| binding.to_lowercase() == target)
        })
    }
    /* WHY: Maps an egui key enum to its string representation used in shortcut storage */
    pub(crate) fn key_to_string(key: egui::Key) -> &'static str {
        match key {
            egui::Key::ArrowDown => "down",
            egui::Key::ArrowLeft => "left",
            egui::Key::ArrowRight => "right",
            egui::Key::ArrowUp => "up",
            egui::Key::Escape => "esc",
            egui::Key::Tab => "tab",
            egui::Key::Backspace => "backspace",
            egui::Key::Enter => "enter",
            egui::Key::Space => "space",
            egui::Key::Delete => "delete",
            egui::Key::Num0 => "0",
            egui::Key::Num1 => "1",
            egui::Key::Num2 => "2",
            egui::Key::Num3 => "3",
            egui::Key::Num4 => "4",
            egui::Key::Num5 => "5",
            egui::Key::Num6 => "6",
            egui::Key::Num7 => "7",
            egui::Key::Num8 => "8",
            egui::Key::Num9 => "9",
            _ => Self::symbol(key),
        }
    }
    fn symbol(key: egui::Key) -> &'static str {
        match key {
            egui::Key::Comma => ",",
            egui::Key::Period => ".",
            egui::Key::Colon => ":",
            egui::Key::Semicolon => ";",
            egui::Key::OpenBracket => "[",
            egui::Key::CloseBracket => "]",
            egui::Key::OpenCurlyBracket => "{",
            egui::Key::CloseCurlyBracket => "}",
            egui::Key::Quote => "'",
            egui::Key::Questionmark => "?",
            egui::Key::Exclamationmark => "!",
            /* WHY: On JIS keyboards, Pipe is Shift+¥ (same physical key as Backslash).
            Map both to "\\" so stored shortcuts are always canonical. */
            egui::Key::Pipe => "\\",
            egui::Key::Backtick => "`",
            egui::Key::Slash => "/",
            egui::Key::Backslash => "\\",
            egui::Key::Minus => "-",
            egui::Key::Equals => "=",
            _ => Self::letter(key),
        }
    }
    fn letter(key: egui::Key) -> &'static str {
        match key {
            egui::Key::A => "a",
            egui::Key::B => "b",
            egui::Key::C => "c",
            egui::Key::D => "d",
            egui::Key::E => "e",
            egui::Key::F => "f",
            egui::Key::G => "g",
            egui::Key::H => "h",
            egui::Key::I => "i",
            egui::Key::J => "j",
            egui::Key::K => "k",
            egui::Key::L => "l",
            egui::Key::M => "m",
            egui::Key::N => "n",
            egui::Key::O => "o",
            egui::Key::P => "p",
            egui::Key::Q => "q",
            egui::Key::R => "r",
            egui::Key::S => "s",
            egui::Key::T => "t",
            egui::Key::U => "u",
            egui::Key::V => "v",
            egui::Key::W => "w",
            egui::Key::X => "x",
            egui::Key::Y => "y",
            egui::Key::Z => "z",
            _ => "",
        }
    }
}
