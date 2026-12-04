use crate::icon::{Icon, IconSize};
use eframe::egui;

pub(super) fn render(ui: &mut egui::Ui, icon: Icon, is_active: &mut bool, changed: &mut bool) {
    if ui
        .add(icon.selected_button(ui, IconSize::Small, *is_active))
        .clicked()
    {
        *is_active = !*is_active;
        *changed = true;
    }
}
