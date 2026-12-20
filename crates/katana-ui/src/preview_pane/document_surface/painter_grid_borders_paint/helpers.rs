use super::*;

pub(super) fn edge_points(
    rect: egui::Rect,
    horizontal: bool,
    far_edge: bool,
) -> (egui::Pos2, egui::Pos2) {
    if horizontal {
        let y = if far_edge { rect.bottom() } else { rect.top() };
        (egui::pos2(rect.left(), y), egui::pos2(rect.right(), y))
    } else {
        let x = if far_edge { rect.right() } else { rect.left() };
        (egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom()))
    }
}

pub(super) fn emit_double(
    painter: &egui::Painter,
    edge: (egui::Pos2, egui::Pos2),
    horizontal: bool,
    inward: f32,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(DOUBLE_STROKE_WIDTH, color);
    for distance in [DOUBLE_EDGE_OFFSET, DOUBLE_INNER_OFFSET] {
        let delta = if horizontal {
            egui::vec2(0.0, inward * distance)
        } else {
            egui::vec2(inward * distance, 0.0)
        };
        painter.line_segment([edge.0 + delta, edge.1 + delta], stroke);
    }
}

pub(super) fn pattern_for_style(style: PreparedBorderStyle) -> Option<(&'static [f32], bool)> {
    match style {
        PreparedBorderStyle::Dotted => Some((&[DOT_LENGTH, GAP_LENGTH], false)),
        PreparedBorderStyle::Dashed | PreparedBorderStyle::MediumDashed => {
            Some((&[DASH_LENGTH, GAP_LENGTH], false))
        }
        PreparedBorderStyle::DashDot | PreparedBorderStyle::MediumDashDot => {
            Some((&[DASH_LENGTH, GAP_LENGTH, DOT_LENGTH, GAP_LENGTH], false))
        }
        PreparedBorderStyle::DashDotDot | PreparedBorderStyle::MediumDashDotDot => Some((
            &[
                DASH_LENGTH,
                GAP_LENGTH,
                DOT_LENGTH,
                GAP_LENGTH,
                DOT_LENGTH,
                GAP_LENGTH,
            ],
            false,
        )),
        PreparedBorderStyle::SlantDashDot => {
            Some((&[DASH_LENGTH, GAP_LENGTH, DOT_LENGTH, GAP_LENGTH], true))
        }
        _ => None,
    }
}
