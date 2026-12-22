use super::*;

#[test]
fn table_geometry_matches_actual_cells_for_two_three_and_four_columns() {
    assert_uniform_table_geometry(
        "| Name | Value |\n| --- | --- |\n| Alpha | One |\n| Beta | Two |",
        &["Name", "Value", "Alpha"],
        2,
    );
    assert_uniform_table_geometry(
        "| Name | Value | Notes |\n| --- | --- | --- |\n| Alpha | One | Short |\n| Beta | Two | Brief |",
        &["Name", "Value", "Notes"],
        3,
    );
    assert_uniform_table_geometry(
        "| Name | Value | Notes | State |\n| --- | --- | --- | --- |\n| Alpha | One | Short | Open |\n| Beta | Two | Brief | Done |",
        &["Name", "Value", "Notes", "State"],
        4,
    );
}

#[test]
fn assert_table_basic_has_balanced_distribution_and_padding() {
    let preview_width = 760.0;
    let shapes = render_section_shapes("### 5.1", "### 5.2", preview_width, 360.0);
    let texts = collect_text_bounds(&shapes);
    let table_rect =
        find_table_rect_for_markers(&shapes, &texts, &["Feature", "Markdown", "Notes"]);

    assert!(
        table_rect.left() >= 4.0 && table_rect.right() <= preview_width - 4.0,
        "table must stay inside panel with ~5px side margins: left={}, right={}, width={}",
        table_rect.left(),
        table_rect.right(),
        preview_width
    );

    let boundaries = vertical_boundaries_in_table(&shapes, table_rect);
    assert_eq!(
        boundaries.len(),
        2,
        "expected 2 vertical separators for 3 columns"
    );

    let edges = vec![
        table_rect.left(),
        boundaries[0],
        boundaries[1],
        table_rect.right(),
    ];
    let widths = [
        edges[1] - edges[0],
        edges[2] - edges[1],
        edges[3] - edges[2],
    ];
    let min_w = widths.iter().copied().fold(f32::INFINITY, f32::min);
    let max_w = widths.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (max_w - min_w) <= 6.0,
        "columns must stay visually even when total width fits: widths={:?}",
        widths
    );

    let separators = horizontal_separators_in_table(&shapes, table_rect);
    let headers: Vec<_> = texts
        .iter()
        .filter(|t| t.text == "Feature" || t.text == "Status" || t.text == "Notes")
        .collect();
    let header_bottom = separators
        .iter()
        .copied()
        .find(|y| *y > headers.iter().map(|h| h.rect.max.y).fold(0.0, f32::max))
        .expect("failed to find header-bottom separator");

    for header in headers {
        let col_idx =
            col_for_text(header.rect, &edges).expect("header text should be inside a column");
        let left_pad = header.rect.left() - edges[col_idx];
        let right_pad = edges[col_idx + 1] - header.rect.right();
        assert!(
            left_pad >= 2.0 && right_pad >= 2.0,
            "header cell should keep horizontal margin (~2.5px): '{}' left_pad={} right_pad={}",
            header.text,
            left_pad,
            right_pad
        );

        let top_pad = header.rect.top() - table_rect.top();
        let bottom_pad = header_bottom - header.rect.bottom();
        assert!(
            top_pad >= 3.9 && bottom_pad >= 3.9,
            "header vertical padding should keep readable top/bottom space: '{}' top_pad={} bottom_pad={}",
            header.text,
            top_pad,
            bottom_pad
        );
    }
}

#[test]
fn assert_table_with_long_content_keeps_short_columns_visible() {
    let preview_width = 760.0;
    let shapes = render_section_shapes("### 5.5", "## 6. Blockquotes", preview_width, 360.0);
    let texts = collect_text_bounds(&shapes);
    let table_rect =
        find_table_rect_for_markers(&shapes, &texts, &["Long Column Test", "ID", "Notes"]);

    assert!(
        table_rect.left() >= 4.0 && table_rect.right() <= preview_width - 4.0,
        "table with long content must stay inside panel with ~5px side margins: left={}, right={}, width={}",
        table_rect.left(),
        table_rect.right(),
        preview_width
    );

    let boundaries = vertical_boundaries_in_table(&shapes, table_rect);
    assert_eq!(
        boundaries.len(),
        2,
        "expected 2 vertical separators for 3 columns"
    );

    let edges = vec![
        table_rect.left(),
        boundaries[0],
        boundaries[1],
        table_rect.right(),
    ];
    let widths = [
        edges[1] - edges[0],
        edges[2] - edges[1],
        edges[3] - edges[2],
    ];

    assert!(
        widths[0] >= 40.0 && widths[2] >= 40.0,
        "short side columns collapsed in the long-content table: widths={:?}",
        widths
    );
    assert!(
        widths[1] > widths[0] && widths[1] > widths[2],
        "long-content column should receive the largest width in the table: widths={:?}",
        widths
    );

    // Ensure short-cell strings fit in their columns with at least small horizontal padding.
    for target in ["ID", "Notes"] {
        let text = texts
            .iter()
            .find(|t| t.text == target)
            .expect("short-cell text missing");
        let col_idx =
            col_for_text(text.rect, &edges).expect("short-cell text should be inside a column");
        let left_pad = text.rect.left() - edges[col_idx];
        let right_pad = edges[col_idx + 1] - text.rect.right();
        assert!(
            left_pad >= 2.0 && right_pad >= 2.0,
            "short-cell text should not touch cell border: '{}' left_pad={} right_pad={}",
            target,
            left_pad,
            right_pad
        );
    }
}

#[test]
fn table_full_tables_block_keeps_vertical_margins() {
    let preview_width = 1200.0;
    let shapes = render_tables_block_shapes(preview_width);
    let texts = collect_text_bounds(&shapes);

    let basic_table_heading = find_text_bounds_contains(&texts, "5.1 Basic Table");
    let aligned_table_heading = find_text_bounds_contains(&texts, "5.2 Table with Alignment");
    let basic_table =
        find_table_rect_for_markers(&shapes, &texts, &["Feature", "Markdown", "Notes"]);

    assert!(
        basic_table.top() - basic_table_heading.rect.bottom() >= 4.0,
        "table top margin is missing: heading_bottom={} table_top={}",
        basic_table_heading.rect.bottom(),
        basic_table.top()
    );
    assert!(
        aligned_table_heading.rect.top() - basic_table.bottom() >= 4.0,
        "table bottom margin is missing: table_bottom={} next_heading_top={}",
        basic_table.bottom(),
        aligned_table_heading.rect.top()
    );
}
