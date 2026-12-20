use super::{ICON_OPACITY, Icon, IconSize, SearchBar};
use eframe::egui;
impl SearchBar<'_> {
    pub(super) fn search_icon(&self, ui: &mut egui::Ui, row_height: f32) -> f32 {
        let icon_slot_width = ui.spacing().icon_width;
        if self.show_search_icon {
            let icon_response = ui.add_sized(
                [icon_slot_width, row_height],
                Icon::Search
                    .image(IconSize::Small)
                    .tint(ui.visuals().text_color().gamma_multiply(ICON_OPACITY)),
            );
            icon_response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::accesskit::Role::Image,
                    ui.is_enabled(),
                    crate::i18n::I18nOps::get()
                        .search
                        .command_global_search
                        .clone(),
                )
            });
        } else {
            /* WHY: Preserve text alignment when the icon is hidden. */
            ui.add_space(icon_slot_width);
        }
        icon_slot_width
    }
    pub(super) fn input(
        &mut self,
        ui: &mut egui::Ui,
        id_source: egui::Id,
        text_width: f32,
    ) -> egui::Response {
        let accessibility_label = self.label();
        let mut text_edit = egui::TextEdit::singleline(self.params.query_mut())
            .id_source(id_source)
            .desired_width(text_width)
            .frame(egui::Frame::NONE);
        if let Some(color) = self.text_color {
            text_edit = text_edit.text_color(color);
        }
        if let Some(hint) = self.hint_text.take() {
            text_edit = text_edit.hint_text(hint);
        }
        let resp = ui.add(text_edit);
        resp.widget_info(|| {
            egui::WidgetInfo::text_edit(
                ui.is_enabled(),
                self.params.query().to_string(),
                self.params.query().to_string(),
                accessibility_label.clone(),
            )
        });
        resp
    }
    fn label(&self) -> String {
        self.hint_text
            .as_ref()
            .map(|hint| hint.text().to_owned())
            .unwrap_or_else(|| {
                crate::i18n::I18nOps::get()
                    .search
                    .command_global_search
                    .clone()
            })
    }
}
