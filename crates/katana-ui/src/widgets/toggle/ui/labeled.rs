use super::super::types::*;
use super::TOGGLE_WIDTH_RATIO;
use eframe::egui;

struct ToggleLayout {
    text_size: egui::Vec2,
    toggle_size: egui::Vec2,
    margin: f32,
    desired_width: f32,
    row_height: f32,
}

impl<'a> egui::Widget for LabeledToggle<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let text_galley = self.text.clone().into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            ui.available_width(),
            egui::TextStyle::Body,
        );
        let layout = measure_layout(ui, self.alignment, text_galley.size());
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(layout.desired_width, layout.row_height),
            egui::Sense::click(),
        );
        let response = prepare_response(ui, rect, self.on, response);
        let (text_x, toggle_x) = positions(
            rect,
            ui.spacing().button_padding.x,
            &layout,
            self.position,
            self.alignment,
        );
        let text_pos = egui::pos2(text_x, rect.center().y - layout.text_size.y / 2.0);
        let toggle_pos = egui::pos2(toggle_x, rect.center().y - layout.toggle_size.y / 2.0);
        let toggle_rect = egui::Rect::from_min_size(toggle_pos, layout.toggle_size);
        let text_color = ui.style().interact(&response).text_color();
        ui.painter().galley(text_pos, text_galley, text_color);
        ToggleOps::paint_switch(ui, toggle_rect, &response, *self.on);
        response
    }
}

fn prepare_response(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    on: &mut bool,
    mut response: egui::Response,
) -> egui::Response {
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CheckBox, ui.is_enabled(), *on, "")
    });
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            ui.style().visuals.widgets.hovered.corner_radius,
            ui.style().visuals.widgets.hovered.bg_fill,
        );
    }
    response
}

fn measure_layout(
    ui: &egui::Ui,
    alignment: ToggleAlignment,
    text_size: egui::Vec2,
) -> ToggleLayout {
    let toggle_size = ui.spacing().interact_size.y * egui::vec2(TOGGLE_WIDTH_RATIO, 1.0);
    let margin = match alignment {
        ToggleAlignment::Attached(value) => value,
        ToggleAlignment::SpaceBetween => 0.0,
    };
    let desired_width = match alignment {
        ToggleAlignment::Attached(_) => {
            text_size.x + toggle_size.x + margin + ui.spacing().button_padding.x * 2.0
        }
        ToggleAlignment::SpaceBetween => ui.available_width(),
    };
    let row_height = text_size
        .y
        .max(toggle_size.y)
        .max(ui.spacing().interact_size.y)
        + ui.spacing().button_padding.y * 2.0;
    ToggleLayout {
        text_size,
        toggle_size,
        margin,
        desired_width,
        row_height,
    }
}

fn positions(
    rect: egui::Rect,
    horizontal_padding: f32,
    layout: &ToggleLayout,
    position: TogglePosition,
    alignment: ToggleAlignment,
) -> (f32, f32) {
    match (position, alignment) {
        (TogglePosition::Right, ToggleAlignment::SpaceBetween) => {
            (rect.left(), rect.right() - layout.toggle_size.x)
        }
        (TogglePosition::Left, ToggleAlignment::SpaceBetween) => {
            (rect.right() - layout.text_size.x, rect.left())
        }
        (TogglePosition::Right, ToggleAlignment::Attached(_)) => {
            let text_x = rect.left() + horizontal_padding;
            (text_x, text_x + layout.text_size.x + layout.margin)
        }
        (TogglePosition::Left, ToggleAlignment::Attached(_)) => {
            let toggle_x = rect.left() + horizontal_padding;
            (toggle_x + layout.toggle_size.x + layout.margin, toggle_x)
        }
    }
}
