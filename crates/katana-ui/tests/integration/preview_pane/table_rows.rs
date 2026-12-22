use super::*;

#[test]
fn assert_table_header_background_matches_border_bounds() {
    let preview_width = 700.0;
    let shapes = render_section_shapes("### 5.1", "### 5.2", preview_width, 360.0);
    let texts = collect_text_bounds(&shapes);
    let table_rect =
        find_table_rect_for_markers(&shapes, &texts, &["Feature", "Markdown", "Notes"]);
    let headers: Vec<_> = texts
        .iter()
        .filter(|t| t.text == "Feature" || t.text == "Status" || t.text == "Notes")
        .collect();
    let header_centers: Vec<_> = headers.iter().map(|t| t.rect.center()).collect();

    let header_bg = shapes
        .iter()
        .filter_map(|shape| {
            if let egui::epaint::Shape::Rect(r) = shape
                && r.fill != egui::Color32::TRANSPARENT
                && r.rect.height() < table_rect.height() * 0.6
                && header_centers.iter().all(|c| r.rect.contains(*c))
            {
                return Some(r.rect);
            }
            None
        })
        .min_by(|a, b| {
            (a.width() * a.height())
                .partial_cmp(&(b.width() * b.height()))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("header background rect was not detected");

    let header_covering_rects = shapes
        .iter()
        .filter_map(|shape| {
            if let egui::epaint::Shape::Rect(r) = shape
                && r.fill != egui::Color32::TRANSPARENT
                && r.rect.height() < table_rect.height() * 0.6
                && header_centers.iter().all(|c| r.rect.contains(*c))
            {
                return Some(r.rect);
            }
            None
        })
        .collect::<Vec<_>>();
    assert_eq!(
        header_covering_rects.len(),
        1,
        "header area should be painted by a single background rect"
    );

    assert!(
        (header_bg.left() - table_rect.left()).abs() <= 1.0
            && (header_bg.right() - table_rect.right()).abs() <= 1.0,
        "header background width should match border: bg={:?} border={:?}",
        header_bg,
        table_rect
    );
    assert!(
        (header_bg.top() - table_rect.top()).abs() <= 1.0,
        "header background top should match border top: bg_top={} border_top={}",
        header_bg.top(),
        table_rect.top()
    );
    let separators = horizontal_separators_in_table(&shapes, table_rect);
    let header_separator = separators
        .first()
        .copied()
        .expect("header separator was not detected");
    assert!(
        (header_bg.bottom() - header_separator).abs() <= 1.0,
        "header background bottom should meet header separator: bg_bottom={} separator={}",
        header_bg.bottom(),
        header_separator
    );
}

#[test]
fn assert_table_multiline_row_short_cells_have_consistent_vertical_alignment() {
    let preview_width = 420.0;
    let shapes = render_section_shapes("### 5.5", "## 6. Blockquotes", preview_width, 420.0);
    let texts = collect_text_bounds(&shapes);
    let table_rect =
        find_table_rect_for_markers(&shapes, &texts, &["Long Column Test", "ID", "Notes"]);
    let separators = horizontal_separators_in_table(&shapes, table_rect);
    let body_top = separators
        .first()
        .copied()
        .expect("header/body separator was not detected");
    let body_bottom = table_rect.bottom();

    let id = texts
        .iter()
        .find(|t| t.text == "ID")
        .expect("ID text was not rendered");
    let notes = texts
        .iter()
        .find(|t| t.text == "Notes")
        .expect("Notes text was not rendered");

    let id_top_pad = id.rect.top() - body_top;
    let notes_top_pad = notes.rect.top() - body_top;
    let id_bottom_pad = body_bottom - id.rect.bottom();
    let notes_bottom_pad = body_bottom - notes.rect.bottom();
    assert!(
        (id_top_pad - notes_top_pad).abs() <= 2.0,
        "short cells should use consistent vertical alignment in multiline rows: id_pad={} notes_pad={}",
        id_top_pad,
        notes_top_pad
    );
    assert!(
        id_top_pad <= id_bottom_pad && notes_top_pad <= notes_bottom_pad,
        "short cells should stay top-aligned in multiline rows: id_top={} id_bottom={} notes_top={} notes_bottom={}",
        id_top_pad,
        id_bottom_pad,
        notes_top_pad,
        notes_bottom_pad
    );
}
