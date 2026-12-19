use crate::app_state::ViewMode;
use crate::theme_bridge::{ThemeBridgeOps, WHITE};
use eframe::egui;

use super::tangochou_consts::*;

mod card;
use card::Card;
/* WHY: Flashcard-style widget for toggling between Code/Preview modes.
Named after Japanese "単語帳 (tangochou)" flash-card notebooks. */
pub(super) struct TangochouWidget<'a> {
    pub view_mode: ViewMode,
    pub label_front: &'a str,
    pub label_back: &'a str,
}
impl<'a> TangochouWidget<'a> {
    /* WHY: Returns Some(action) when clicked so caller owns the dispatch. */
    pub fn show(self, ui: &mut egui::Ui) -> Option<crate::app_state::AppAction> {
        let is_code = self.view_mode == ViewMode::CodeOnly;

        let (card, response) = Self::allocate(ui);
        self.draw_cards(ui, &card, response.hovered(), is_code);
        Self::ring(ui, card.ring_center);
        if response.clicked() {
            let next_mode = if is_code {
                ViewMode::PreviewOnly
            } else {
                ViewMode::CodeOnly
            };
            return Some(crate::app_state::AppAction::SetViewMode(next_mode));
        }

        None
    }
    fn allocate(ui: &mut egui::Ui) -> (Card, egui::Response) {
        let total_w = ui.available_width();
        let card_w = total_w - CARD_PADDING * 2.0;

        let base_pos = ui.cursor().min + egui::vec2(CARD_PADDING, CARD_TOP_OFFSET);
        let ring_center = base_pos + egui::vec2(RING_X_OFFSET, CARD_HEIGHT * CARD_CENTER_RATIO);

        let back_angle = CARD_BACK_ANGLE_DEG.to_radians();
        let drop_y = (card_w - RING_X_OFFSET) * back_angle.sin();
        let needed_h = CARD_HEIGHT + drop_y + CARD_EXTRA_H_PAD;

        let (_alloc_rect, response) =
            ui.allocate_exact_size(egui::vec2(total_w, needed_h), egui::Sense::click());
        let rect = egui::Rect::from_min_size(base_pos, egui::vec2(card_w, CARD_HEIGHT));
        (Card { rect, ring_center }, response)
    }
    fn draw_cards(&self, ui: &egui::Ui, card: &Card, hovered: bool, is_code: bool) {
        let back_angle = CARD_BACK_ANGLE_DEG.to_radians();
        let (actual_back_angle, actual_front_angle) = if hovered {
            (
                back_angle + CARD_HOVER_BACK_EXTRA_DEG.to_radians(),
                -CARD_HOVER_FRONT_OFFSET_DEG.to_radians(),
            )
        } else {
            (back_angle, 0.0f32)
        };
        let (front_bg, back_bg) = Self::colors(ui);
        let (front_text, back_text) = if is_code {
            (self.label_front, self.label_back)
        } else {
            (self.label_back, self.label_front)
        };
        card.draw(ui, actual_back_angle, back_bg, back_text, false);
        card.draw(ui, actual_front_angle, front_bg, front_text, true);
    }
    fn colors(ui: &egui::Ui) -> (egui::Color32, egui::Color32) {
        let is_dark = ui.visuals().dark_mode;
        let back_bg = ThemeBridgeOps::from_gray(if is_dark {
            CARD_GRAY_DARK_BACK
        } else {
            CARD_GRAY_LIGHT_BACK
        });
        let front_bg = ThemeBridgeOps::from_gray(if is_dark {
            CARD_GRAY_DARK_FRONT
        } else {
            CARD_GRAY_LIGHT_FRONT
        });
        (front_bg, back_bg)
    }
    fn ring(ui: &egui::Ui, ring_center: egui::Pos2) {
        let is_dark = ui.visuals().dark_mode;
        /* WHY: Layered ring strokes give a 3-D metallic binder-ring appearance. */
        let ring_color = ThemeBridgeOps::from_gray(if is_dark {
            RING_GRAY_DARK
        } else {
            RING_GRAY_LIGHT
        });
        let ring_shadow = ThemeBridgeOps::from_black_alpha(RING_ALPHA);
        ui.painter().circle_stroke(
            ring_center,
            RING_RADIUS,
            egui::Stroke::new(RING_STROKE_MAIN, ring_color),
        );
        ui.painter().circle_stroke(
            ring_center,
            RING_RADIUS_OUTER,
            egui::Stroke::new(RING_STROKE_ACCENT, ring_shadow),
        );
        ui.painter().circle_stroke(
            ring_center,
            RING_RADIUS_INNER,
            egui::Stroke::new(RING_STROKE_ACCENT, ring_shadow),
        );
        Self::ring_highlight(ui, ring_center);
    }
    fn ring_highlight(ui: &egui::Ui, ring_center: egui::Pos2) {
        /* WHY: Highlight segment makes the ring look metallic/3D. */
        ui.painter().line_segment(
            [
                ring_center - egui::vec2(HIGHLIGHT_X1, HIGHLIGHT_Y1),
                ring_center - egui::vec2(HIGHLIGHT_X2, HIGHLIGHT_Y2),
            ],
            egui::Stroke::new(
                HIGHLIGHT_STROKE_W,
                WHITE.linear_multiply(HIGHLIGHT_ALPHA_MUL),
            ),
        );
    }
}
