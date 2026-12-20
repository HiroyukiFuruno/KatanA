use super::*;
pub(super) struct Card {
    pub(super) rect: egui::Rect,
    pub(super) ring_center: egui::Pos2,
}
impl Card {
    fn rotate(&self, angle: f32, p: egui::Pos2) -> egui::Pos2 {
        let ring_center = self.ring_center;
        let dx = p.x - ring_center.x;
        let dy = p.y - ring_center.y;
        let (sin_a, cos_a) = angle.sin_cos();
        egui::Pos2::new(
            ring_center.x + dx * cos_a - dy * sin_a,
            ring_center.y + dx * sin_a + dy * cos_a,
        )
    }
    pub(super) fn draw(
        &self,
        ui: &egui::Ui,
        angle: f32,
        bg: egui::Color32,
        text: &str,
        is_front: bool,
    ) {
        let rect = self.rect;
        let ring_center = self.ring_center;
        let rotate_pos = |p| self.rotate(angle, p);
        let stroke_col = ui.visuals().widgets.noninteractive.bg_stroke.color;
        let corners = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ]
        .map(rotate_pos);
        Self::background(ui, corners, bg, is_front);
        let hole_pos = rotate_pos(ring_center);
        ui.painter()
            .circle_filled(hole_pos, HOLE_RADIUS, ui.visuals().window_fill());
        ui.painter().circle_stroke(
            hole_pos,
            HOLE_RADIUS,
            egui::Stroke::new(BACK_BORDER_W, stroke_col),
        );
        self.label(ui, text, is_front, angle);
    }
    fn background(
        ui: &egui::Ui,
        corners: [egui::Pos2; CORNER_COUNT],
        bg: egui::Color32,
        is_front: bool,
    ) {
        let stroke_col = ui.visuals().widgets.noninteractive.bg_stroke.color;
        let selection_col = ui.visuals().selection.bg_fill;
        if is_front {
            ui.painter().add(egui::Shape::convex_polygon(
                corners.map(|p| p + SHADOW_OFFSET).into(),
                ThemeBridgeOps::from_black_alpha(SHADOW_ALPHA),
                egui::Stroke::NONE,
            ));
        }

        let border_w = match is_front {
            true => FRONT_BORDER_W,
            false => BACK_BORDER_W,
        };
        let border_col = match is_front {
            true => selection_col,
            false => stroke_col,
        };
        ui.painter().add(egui::Shape::convex_polygon(
            corners.into(),
            bg,
            egui::Stroke::new(border_w, border_col),
        ));
    }
    fn label(&self, ui: &egui::Ui, text: &str, is_front: bool, angle: f32) {
        let rect = self.rect;
        let text_color = if is_front {
            ui.visuals().text_color()
        } else {
            ui.visuals()
                .text_color()
                .linear_multiply(HIGHLIGHT_ALPHA_MUL)
        };
        let galley = ui.painter().layout_no_wrap(
            text.to_owned(),
            egui::FontId::proportional(TEXT_SIZE),
            text_color,
        );
        let text_center = rect.center() + egui::vec2(TEXT_X_OFFSET, 0.0);
        let text_tl = text_center - galley.size() / 2.0;

        let mut shape =
            egui::epaint::TextShape::new(self.rotate(angle, text_tl), galley, text_color);
        shape.angle = angle;
        ui.painter().add(egui::Shape::Text(shape));
    }
}
const CORNER_COUNT: usize = 4;
