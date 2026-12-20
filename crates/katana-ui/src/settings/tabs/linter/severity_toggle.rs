use crate::i18n::LinterTranslations;
use eframe::egui;
use katana_platform::settings::types::RuleSeverity;

pub(crate) const SEVERITY_TOGGLE_WIDTH: f32 = 180.0;
pub(crate) const SEVERITY_SEGMENT_HEIGHT: f32 = 24.0;
const SEVERITY_RADIUS: f32 = 6.0;

const DIVIDER_PADDING: f32 = 3.0;
const SEVERITY_FONT_SIZE: f32 = 11.0;

pub(crate) struct SeverityToggleOps;

const SEG_COUNT: usize = 3;
/* WHY: 3-segment control styled like a modern pill/chip toggle.
 * Each segment is a clickable region; the active one is filled with the selection colour.
 * Layout: [  Ignore  |  Warning  |  Error  ]
 * Returns the newly selected severity (unchanged if nothing was clicked). */
impl SeverityToggleOps {
    fn segments(msgs: &LinterTranslations) -> [(RuleSeverity, &str); SEG_COUNT] {
        [
            (RuleSeverity::Ignore, &msgs.severity_ignore),
            (RuleSeverity::Warning, &msgs.severity_warning),
            (RuleSeverity::Error, &msgs.severity_error),
        ]
    }
    pub(crate) fn render_severity_segment_toggle(
        ui: &mut egui::Ui,
        id_prefix: &str,
        current: RuleSeverity,
        msgs: &LinterTranslations,
    ) -> RuleSeverity {
        let segments = Self::segments(msgs);
        let total_w = SEVERITY_TOGGLE_WIDTH;
        let h = SEVERITY_SEGMENT_HEIGHT;
        let (outer_rect, _) = ui.allocate_exact_size(egui::vec2(total_w, h), egui::Sense::hover());

        if !ui.is_rect_visible(outer_rect) {
            return current;
        }
        Self::container(ui, outer_rect);
        let mut new_severity = current;

        for (i, (sev, label)) in segments.iter().enumerate() {
            let seg_rect = Self::segment_rect(outer_rect, i);
            let seg_id = ui.id().with(format!("{}_{}", id_prefix, i));
            let sense = egui::Sense::click();
            let seg_response = ui.interact(seg_rect, seg_id, sense);

            let is_active = *sev == current;
            let is_hovered = seg_response.hovered();
            Self::background(ui, seg_rect, i, is_active, is_hovered);
            Self::label(ui, seg_rect, label, is_active);
            if seg_response.clicked() {
                new_severity = *sev;
            }
        }

        new_severity
    }
    fn segment_rect(outer_rect: egui::Rect, i: usize) -> egui::Rect {
        let seg_w = SEVERITY_TOGGLE_WIDTH / SEG_COUNT as f32;
        egui::Rect::from_min_size(
            egui::pos2(outer_rect.min.x + i as f32 * seg_w, outer_rect.min.y),
            egui::vec2(seg_w, SEVERITY_SEGMENT_HEIGHT),
        )
    }
    fn container(ui: &egui::Ui, outer_rect: egui::Rect) {
        let inactive_bg = ui.visuals().widgets.inactive.bg_fill;
        let border_color = ui.visuals().widgets.inactive.bg_stroke.color;
        ui.painter().rect(
            outer_rect,
            SEVERITY_RADIUS,
            inactive_bg,
            egui::Stroke::new(1.0, border_color),
            egui::StrokeKind::Inside,
        );
    }
    fn corners(i: usize) -> egui::CornerRadius {
        if i == 0 {
            egui::CornerRadius {
                nw: SEVERITY_RADIUS as u8,
                sw: SEVERITY_RADIUS as u8,
                ne: 0,
                se: 0,
            }
        } else if i == SEG_COUNT - 1 {
            egui::CornerRadius {
                nw: 0,
                sw: 0,
                ne: SEVERITY_RADIUS as u8,
                se: SEVERITY_RADIUS as u8,
            }
        } else {
            egui::CornerRadius::ZERO
        }
    }
    fn background(
        ui: &egui::Ui,
        seg_rect: egui::Rect,
        i: usize,
        is_active: bool,
        is_hovered: bool,
    ) {
        let selection_color = ui.visuals().selection.bg_fill;
        let border_color = ui.visuals().widgets.inactive.bg_stroke.color;
        let bg = if is_active {
            selection_color
        } else if is_hovered {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            crate::theme_bridge::TRANSPARENT
        };
        let corner_radius = Self::corners(i);
        ui.painter().rect_filled(seg_rect, corner_radius, bg);

        /* WHY: Draw divider lines between segments (not at left edge). */
        if i > 0 {
            let div_x = seg_rect.min.x;
            ui.painter().line_segment(
                [
                    egui::pos2(div_x, seg_rect.min.y + DIVIDER_PADDING),
                    egui::pos2(div_x, seg_rect.max.y - DIVIDER_PADDING),
                ],
                egui::Stroke::new(1.0, border_color),
            );
        }
    }
    fn label(ui: &egui::Ui, seg_rect: egui::Rect, label: &str, is_active: bool) {
        let text_color_active = ui.visuals().selection.stroke.color;
        let text_color_inactive = ui.visuals().widgets.inactive.fg_stroke.color;
        let text_col = if is_active {
            text_color_active
        } else {
            text_color_inactive
        };
        let galley = ui.painter().layout_no_wrap(
            label.to_string(),
            egui::FontId::proportional(SEVERITY_FONT_SIZE),
            text_col,
        );
        let text_pos = egui::pos2(
            seg_rect.center().x - galley.size().x / 2.0,
            seg_rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(text_pos, galley, text_col);
    }
}
