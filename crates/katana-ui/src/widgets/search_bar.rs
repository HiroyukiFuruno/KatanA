use crate::icon::{Icon, IconSize};
use eframe::egui;

mod input;
mod layout;
mod params;
mod toggle;

use params::SearchParamsRef;

const ICON_OPACITY: f32 = 0.5;

pub struct SearchBar<'a> {
    params: SearchParamsRef<'a>,
    hint_text: Option<egui::WidgetText>,
    desired_width: Option<f32>,
    text_color: Option<egui::Color32>,
    show_search_icon: bool,
    show_toggles: bool,
    id_source: Option<egui::Id>,
}

impl<'a> SearchBar<'a> {
    pub fn new(params: &'a mut crate::state::search::SearchParams) -> Self {
        Self {
            params: SearchParamsRef::Full(params),
            hint_text: None,
            desired_width: None,
            text_color: None,
            show_search_icon: true,
            show_toggles: true,
            id_source: None,
        }
    }

    pub fn simple(query: &'a mut String) -> Self {
        Self {
            params: SearchParamsRef::Simple(query),
            hint_text: None,
            desired_width: None,
            text_color: None,
            show_search_icon: false,
            show_toggles: false,
            id_source: None,
        }
    }

    pub fn id_source(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_source = Some(egui::Id::new(id));
        self
    }

    pub fn show_search_icon(mut self, enabled: bool) -> Self {
        self.show_search_icon = enabled;
        self
    }

    pub fn show_toggles(mut self, enabled: bool) -> Self {
        self.show_toggles = enabled;
        self
    }

    pub fn hint_text(mut self, hint: impl Into<egui::WidgetText>) -> Self {
        self.hint_text = Some(hint.into());
        self
    }

    pub fn desired_width(mut self, width: f32) -> Self {
        self.desired_width = Some(width);
        self
    }

    pub fn text_color(mut self, color: egui::Color32) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let frame = egui::Frame::NONE
            .fill(ui.visuals().extreme_bg_color)
            .inner_margin(egui::Margin::symmetric(
                layout::PADDING_X as i8,
                layout::PADDING_Y as i8,
            ))
            .corner_radius(layout::ROUNDING_RADIUS);

        let mut changed = false;
        /* WHY: Pre-compute row_height to constrain allocate_ui_with_layout call */
        let row_height = ui.spacing().interact_size.y;

        let inner_resp = frame.show(ui, |ui| self.row(ui, row_height, &mut changed));
        let mut final_resp = inner_resp.inner;
        if final_resp.has_focus() {
            let stroke = egui::Stroke::new(1.0, ui.visuals().selection.bg_fill);
            /* WHY: Draw border inside frame bounds to prevent expansion */
            let rect = inner_resp.response.rect.shrink(stroke.width);
            ui.painter().add(egui::Shape::rect_stroke(
                rect,
                layout::ROUNDING_RADIUS,
                stroke,
                egui::StrokeKind::Inside,
            ));
        }
        if changed {
            final_resp.mark_changed();
        }
        final_resp
    }
    fn row(&mut self, ui: &mut egui::Ui, row_height: f32, changed: &mut bool) -> egui::Response {
        let content_width = layout::content_width(ui, self.desired_width);
        ui.set_max_height(row_height);
        ui.set_min_width(content_width);
        ui.set_max_width(content_width);

        /* WHY: Determine ID FIRST, before drawing any conditional widgets that could offset next_auto_id */
        let id_source = self.id_source.unwrap_or_else(|| ui.next_auto_id());
        ui.allocate_ui_with_layout(
            egui::vec2(content_width, row_height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| self.controls(ui, row_height, content_width, id_source, changed),
        )
        .inner
    }
    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        row_height: f32,
        content_width: f32,
        id_source: egui::Id,
        changed: &mut bool,
    ) -> egui::Response {
        let has_toggles = self.show_toggles && matches!(self.params, SearchParamsRef::Full(_));
        let query_empty = self.params.query().is_empty();
        ui.spacing_mut().item_spacing.x = layout::ITEM_SPACING;
        let icon_slot_width = self.search_icon(ui, row_height);
        let trailing_width = layout::trailing_width(ui, has_toggles, !query_empty);
        let text_width =
            (content_width - icon_slot_width - trailing_width).max(layout::MIN_TEXT_INPUT_WIDTH);
        let resp = self.input(ui, id_source, text_width);
        *changed |= resp.changed();
        toggle::render_controls(ui, &mut self.params, has_toggles, query_empty, changed);
        resp
    }
}
