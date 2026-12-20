use super::ShortcutsTabOps;
use super::capture::{CAPTURE_MODAL_BODY_SPACING_MID, CAPTURE_MODAL_FONT_SIZE};
use eframe::egui;

const BOX_INNER_MARGIN_X: i8 = 16;
const BOX_INNER_MARGIN_Y: i8 = 10;

impl ShortcutsTabOps {
    pub(super) fn render_shortcut_box(
        ui: &mut egui::Ui,
        temp: &Option<String>,
        is_mac: bool,
        i18n: &crate::i18n::I18nMessages,
    ) {
        ui.add_space(CAPTURE_MODAL_BODY_SPACING_MID);
        let mut frame = egui::Frame::NONE
            .fill(ui.visuals().extreme_bg_color)
            .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            .inner_margin(egui::Margin::symmetric(
                BOX_INNER_MARGIN_X,
                BOX_INNER_MARGIN_Y,
            ));
        frame.stroke = ui.visuals().selection.stroke;
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::widgets::AlignCenter::new()
                .shrink_to_fit(true)
                .content(|ui| Self::render_shortcut_value(ui, temp, is_mac, i18n))
                .show(ui);
        });
    }

    fn render_shortcut_value(
        ui: &mut egui::Ui,
        temp: &Option<String>,
        is_mac: bool,
        i18n: &crate::i18n::I18nMessages,
    ) {
        if let Some(shortcut) = temp {
            crate::widgets::ShortcutWidget::new(shortcut).ui(ui);
            return;
        }
        let parts = Self::held_modifiers(ui.input(|input| input.modifiers), is_mac);
        if parts.is_empty() {
            ui.label(
                egui::RichText::new(&i18n.settings.shortcuts.capture_prompt)
                    .weak()
                    .size(CAPTURE_MODAL_FONT_SIZE),
            );
        } else {
            crate::widgets::ShortcutWidget::new(&parts.join("+")).ui(ui);
        }
    }

    pub(super) fn render_capture_hint(ui: &mut egui::Ui, i18n: &crate::i18n::I18nMessages) {
        ui.add_space(CAPTURE_MODAL_BODY_SPACING_MID);
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::I18nOps::tf(
                        "{confirm} / {cancel}",
                        &[
                            ("confirm", &i18n.settings.shortcuts.confirm_key),
                            ("cancel", &i18n.settings.shortcuts.cancel_key),
                        ],
                    ))
                    .weak(),
                );
            })
            .show(ui);
        ui.add_space(CAPTURE_MODAL_BODY_SPACING_MID);
    }

    fn held_modifiers(modifiers: egui::Modifiers, is_mac: bool) -> Vec<&'static str> {
        let mut parts = Vec::new();
        if modifiers.ctrl {
            parts.push(if is_mac { "ctrl" } else { "primary" });
        }
        if modifiers.mac_cmd {
            parts.push(if is_mac { "primary" } else { "win" });
        }
        if modifiers.shift {
            parts.push("shift");
        }
        if modifiers.alt {
            parts.push("alt");
        }
        parts
    }
}
