use super::*;

pub(super) fn render_tables_block_shapes(preview_width: f32) -> Vec<egui::epaint::Shape> {
    render_section_shapes(
        "## 5. Tables (GFM)",
        "## 6. Blockquotes",
        preview_width,
        1600.0,
    )
}

pub(super) fn raw_input_for_size(width: f32, height: f32) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(width, height),
        )),
        ..Default::default()
    }
}

pub(super) fn find_text_bounds_contains<'a>(
    texts: &'a [TextBounds],
    needle: &str,
) -> &'a TextBounds {
    texts
        .iter()
        .find(|t| t.text.contains(needle))
        .expect("expected text marker was not rendered")
}

pub(super) fn collect_text_bounds(shapes: &[egui::epaint::Shape]) -> Vec<TextBounds> {
    let mut texts = Vec::new();
    for shape in shapes {
        if let egui::epaint::Shape::Text(text) = shape {
            let text_str = text.galley.text().trim().to_string();
            if text_str.is_empty() {
                continue;
            }
            let rect = egui::Rect::from_min_max(
                egui::pos2(
                    text.pos.x + text.galley.rect.min.x,
                    text.pos.y + text.galley.rect.min.y,
                ),
                egui::pos2(
                    text.pos.x + text.galley.rect.max.x,
                    text.pos.y + text.galley.rect.max.y,
                ),
            );
            texts.push(TextBounds {
                text: text_str,
                rect,
            });
        }
    }
    texts
}

pub(super) fn find_table_rect_for_markers(
    shapes: &[egui::epaint::Shape],
    texts: &[TextBounds],
    markers: &[&str],
) -> egui::Rect {
    let marker_centers: Vec<_> = markers
        .iter()
        .filter_map(|marker| {
            texts
                .iter()
                .find(|t| t.text.contains(*marker))
                .map(|t| t.rect.center())
        })
        .collect();

    assert_eq!(
        marker_centers.len(),
        markers.len(),
        "not all marker texts were rendered: {:?}",
        markers
    );

    let mut candidates = Vec::new();
    for shape in shapes {
        if let egui::epaint::Shape::Rect(rect_shape) = shape {
            if rect_shape.stroke.width <= 0.0 || rect_shape.rect.width() < 80.0 {
                continue;
            }
            if marker_centers
                .iter()
                .all(|center| rect_shape.rect.contains(*center))
            {
                candidates.push(rect_shape.rect);
            }
        }
    }

    candidates
        .into_iter()
        .max_by(|a, b| {
            let area_a = a.width() * a.height();
            let area_b = b.width() * b.height();
            area_a
                .partial_cmp(&area_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("failed to detect table border rectangle")
}

pub(super) fn vertical_boundaries_in_table(
    shapes: &[egui::epaint::Shape],
    table_rect: egui::Rect,
) -> Vec<f32> {
    let mut xs = Vec::new();
    for shape in shapes {
        if let egui::epaint::Shape::LineSegment { points, .. } = shape {
            let is_vertical = (points[0].x - points[1].x).abs() < 1.0;
            let line_height = (points[0].y - points[1].y).abs();
            if !is_vertical || line_height < table_rect.height() * 0.4 {
                continue;
            }
            let x = points[0].x;
            let y_min = points[0].y.min(points[1].y);
            let y_max = points[0].y.max(points[1].y);
            if x > table_rect.left()
                && x < table_rect.right()
                && y_min <= table_rect.bottom()
                && y_max >= table_rect.top()
            {
                xs.push(x);
            }
        }
    }

    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut dedup: Vec<f32> = Vec::new();
    for x in xs {
        if dedup
            .last()
            .map(|prev| (x - *prev).abs() > 1.0)
            .unwrap_or(true)
        {
            dedup.push(x);
        }
    }
    dedup
}

pub(super) fn horizontal_separators_in_table(
    shapes: &[egui::epaint::Shape],
    table_rect: egui::Rect,
) -> Vec<f32> {
    let mut ys = Vec::new();
    for shape in shapes {
        if let egui::epaint::Shape::LineSegment { points, .. } = shape {
            let is_horizontal = (points[0].y - points[1].y).abs() < 1.0;
            let line_width = (points[0].x - points[1].x).abs();
            if !is_horizontal || line_width < table_rect.width() * 0.8 {
                continue;
            }
            let y = points[0].y;
            if y > table_rect.top() && y < table_rect.bottom() {
                ys.push(y);
            }
        }
    }

    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ys.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    ys
}

pub(super) fn col_for_text(text_rect: egui::Rect, edges: &[f32]) -> Option<usize> {
    let x = text_rect.center().x;
    (0..edges.len().saturating_sub(1)).find(|idx| x >= edges[*idx] && x <= edges[*idx + 1])
}
