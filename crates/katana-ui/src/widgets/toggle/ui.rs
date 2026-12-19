use super::types::*;

mod labeled;

pub const TOGGLE_WIDTH_RATIO: f32 = 2.0;
pub const TOGGLE_RADIUS_RATIO: f32 = 0.5;
pub const TOGGLE_CIRCLE_RATIO: f32 = 0.75;
pub const TOGGLE_ATTACHED_DEFAULT_MARGIN: f32 = 8.0;

impl ToggleOps {
    pub fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
        Self::switch_labeled(ui, on, "")
    }

    pub fn switch_labeled(
        ui: &mut egui::Ui,
        on: &mut bool,
        label: impl Into<String>,
    ) -> egui::Response {
        let label = label.into();
        let desired_size = ui.spacing().interact_size.y * egui::vec2(TOGGLE_WIDTH_RATIO, 1.0);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::CheckBox,
                ui.is_enabled(),
                *on,
                label.clone(),
            )
        });

        Self::paint_switch(ui, rect, &response, *on);

        response
    }

    pub fn paint_switch(ui: &mut egui::Ui, rect: egui::Rect, response: &egui::Response, on: bool) {
        if ui.is_rect_visible(rect) {
            let how_on = ui.ctx().animate_bool(response.id, on);
            let visuals = ui.style().interact_selectable(response, on);
            let rect = rect.expand(visuals.expansion);
            let radius = TOGGLE_RADIUS_RATIO * rect.height();

            ui.painter().rect(
                rect,
                radius,
                visuals.bg_fill,
                Self::track_stroke(ui, visuals.bg_stroke),
                egui::StrokeKind::Inside,
            );
            let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
            let center = egui::pos2(circle_x, rect.center().y);
            ui.painter().circle(
                center,
                TOGGLE_CIRCLE_RATIO * radius,
                visuals.bg_fill,
                visuals.fg_stroke,
            );
        }
    }

    fn track_stroke(ui: &egui::Ui, stroke: egui::Stroke) -> egui::Stroke {
        const DIM_ALPHA_THRESHOLD: u8 = 30;
        if stroke.is_empty() || stroke.color.a() < DIM_ALPHA_THRESHOLD {
            let hovered_stroke = ui.style().visuals.widgets.hovered.bg_stroke;
            /* WHY: Keep the border as visible as hover state for discoverability. */
            egui::Stroke::new(1.0, hovered_stroke.color)
        } else {
            stroke
        }
    }
}
