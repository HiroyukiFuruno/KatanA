use crate::integration::harness_utils::flatten_clipped_shapes;
use eframe::egui;
use katana_ui::preview_pane::PreviewPane;
use std::path::Path;

fn extract_section(source: &str, start_marker: &str, end_marker: &str) -> String {
    let start_pos = source.find(start_marker).unwrap() + start_marker.len();
    let after_start = source[start_pos..]
        .find('\n')
        .map(|p| start_pos + p + 1)
        .unwrap_or(start_pos);
    let end_pos = source[after_start..]
        .find(end_marker)
        .map(|p| after_start + p)
        .unwrap_or(source.len());
    source[after_start..end_pos].trim().to_string()
}

#[derive(Clone)]
struct TextBounds {
    text: String,
    rect: egui::Rect,
}

fn render_section_shapes(
    start_marker: &str,
    end_marker: &str,
    preview_width: f32,
    preview_height: f32,
) -> Vec<egui::epaint::Shape> {
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fixtures/sample.md"),
    )
    .expect("failed to read sample.md");
    let section_md = extract_section(&source, start_marker, end_marker);

    render_markdown_shapes(&section_md, preview_width, preview_height)
}

fn render_markdown_shapes(
    markdown: &str,
    preview_width: f32,
    preview_height: f32,
) -> Vec<egui::epaint::Shape> {
    let mut pane = PreviewPane::default();
    pane.update_markdown_sections(markdown, Path::new("/tmp/sample_section.md"));

    let ctx = egui::Context::default();
    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(preview_width, preview_height),
        )),
        ..Default::default()
    };

    // Render twice to stabilize one-frame-delayed geometry updates.
    let _ = crate::IntegrationUiOps::run(&ctx, raw_input.clone(), |ctx| {
        egui::CentralPanel::default().show_inside(ctx, |ui| pane.show(ui));
    });
    let output = crate::IntegrationUiOps::run(&ctx, raw_input, |ctx| {
        egui::CentralPanel::default().show_inside(ctx, |ui| pane.show(ui));
    });

    flatten_clipped_shapes(&output.shapes)
}

fn assert_uniform_table_geometry(markdown: &str, markers: &[&str], expected_columns: usize) {
    let shapes = render_markdown_shapes(markdown, 900.0, 500.0);
    let texts = collect_text_bounds(&shapes);
    let table = find_table_rect_for_markers(&shapes, &texts, markers);
    let boundaries = vertical_boundaries_in_table(&shapes, table);
    assert_eq!(
        boundaries.len(),
        expected_columns - 1,
        "expected one separator between each of {expected_columns} columns"
    );
    let mut edges = Vec::with_capacity(expected_columns + 1);
    edges.push(table.left());
    edges.extend(boundaries);
    edges.push(table.right());
    let widths: Vec<_> = edges.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let min_width = widths.iter().copied().fold(f32::INFINITY, f32::min);
    let max_width = widths.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    assert!(
        max_width - min_width <= 8.0,
        "table frame and measured separators must agree for {expected_columns} columns: {widths:?}"
    );
    for marker in markers {
        let text = find_text_bounds_contains(&texts, marker);
        let column = col_for_text(text.rect, &edges)
            .unwrap_or_else(|| panic!("header {marker:?} is outside all column boundaries"));
        assert!(
            text.rect.left() >= edges[column] - 1.0 && text.rect.right() <= edges[column + 1] + 1.0,
            "header {marker:?} must remain inside its measured column: rect={:?}, edges={:?}",
            text.rect,
            edges
        );
    }
}

#[path = "table_measurement_support.rs"]
mod table_measurement_support;
use table_measurement_support::*;

#[path = "table_columns.rs"]
mod table_columns;

#[path = "table_resize.rs"]
mod table_resize;

#[path = "table_rows.rs"]
mod table_rows;
