use egui::{Rect, Shape, Ui, layers::ShapeIdx, pos2};

const TABLE_HEADER_ALPHA: f32 = 0.3;

pub(crate) struct KatanaTableDecorations;

impl KatanaTableDecorations {
    fn header_fill_rect(frame_rect: Rect, header_bounds: (f32, f32), num_rows: usize) -> Rect {
        let (_, header_bottom) = header_bounds;
        let bottom = if num_rows == 0 {
            frame_rect.bottom()
        } else {
            header_bottom.max(frame_rect.top()).min(frame_rect.bottom())
        };
        Rect::from_min_max(frame_rect.min, pos2(frame_rect.right(), bottom))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_decorations(
        ui: &mut Ui,
        frame_rect: Rect,
        header_bg_idx: Option<ShapeIdx>,
        header_bounds: Option<(f32, f32)>,
        col_boundaries: &[f32],
        num_rows: usize,
        row_bg_indices: &[(usize, ShapeIdx)],
        row_bounds: &[(f32, f32)],
    ) {
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let inset = frame_rect.shrink(stroke.width);
        Self::draw_header(ui, frame_rect, header_bg_idx, header_bounds, num_rows);
        Self::draw_row_backgrounds(ui, inset, num_rows, row_bg_indices, row_bounds);
        let x_range = frame_rect.left()..=frame_rect.right();
        let y_range = frame_rect.top()..=frame_rect.bottom();
        for &x in col_boundaries {
            ui.painter().vline(x, y_range.clone(), stroke);
        }

        for (_, bottom_y) in row_bounds.iter().take(num_rows.saturating_sub(1)) {
            ui.painter().hline(x_range.clone(), *bottom_y, stroke);
        }

        ui.painter().add(egui::Shape::rect_stroke(
            frame_rect,
            ui.visuals().widgets.noninteractive.corner_radius,
            stroke,
            egui::StrokeKind::Inside,
        ));
    }

    fn draw_header(
        ui: &Ui,
        frame_rect: Rect,
        header_bg_idx: Option<ShapeIdx>,
        header_bounds: Option<(f32, f32)>,
        num_rows: usize,
    ) {
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let inset = frame_rect.shrink(stroke.width);
        if let (Some(shape_idx), Some(bounds)) = (header_bg_idx, header_bounds) {
            let fill = Self::header_fill_rect(frame_rect, bounds, num_rows);
            /* WHY: Clamp header fill to inset bounds so it sits inside the border stroke. */
            let fill_clamped = Rect::from_min_max(
                inset.min,
                pos2(inset.right(), fill.bottom().min(inset.bottom())),
            );
            let color = ui
                .visuals()
                .selection
                .bg_fill
                .gamma_multiply(TABLE_HEADER_ALPHA);
            ui.painter().set(
                shape_idx,
                Shape::rect_filled(fill_clamped, egui::CornerRadius::ZERO, color),
            );
            /* WHY: Draw header/body separator only when body rows exist. */
            if num_rows > 0 {
                let (_, header_bottom) = bounds;
                ui.painter()
                    .hline(frame_rect.x_range(), header_bottom, stroke);
            }
        }
    }
    fn draw_row_backgrounds(
        ui: &Ui,
        inset: Rect,
        num_rows: usize,
        row_bg_indices: &[(usize, ShapeIdx)],
        row_bounds: &[(f32, f32)],
    ) {
        for &(row_idx, shape_idx) in row_bg_indices {
            if let Some(&(top_y, mut bottom_y)) = row_bounds.get(row_idx) {
                if row_idx == num_rows.saturating_sub(1) {
                    bottom_y = inset.bottom();
                }
                ui.painter().set(
                    shape_idx,
                    Shape::rect_filled(
                        Rect::from_min_max(
                            pos2(inset.left(), top_y),
                            pos2(inset.right(), bottom_y),
                        ),
                        egui::CornerRadius::ZERO,
                        ui.visuals().faint_bg_color,
                    ),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, pos2, vec2};

    #[test]
    fn test_draw_decorations_basic() {
        let ctx = Context::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
        let builder = egui::UiBuilder::new().max_rect(rect);
        let mut ui = Ui::new(ctx, egui::Id::new("test"), builder);

        let frame_rect = Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 110.0));
        let boundaries = vec![30.0, 80.0];

        KatanaTableDecorations::draw_decorations(
            &mut ui,
            frame_rect,
            None,
            Some((10.0, 30.0)),
            &boundaries,
            0,
            &[],
            &[],
        );
    }
}
