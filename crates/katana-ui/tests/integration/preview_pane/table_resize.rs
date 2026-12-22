use super::*;

#[test]
fn assert_tables_follow_dynamic_width_allocation_rules() {
    let preview_width = 1200.0;
    let shapes = render_tables_block_shapes(preview_width);
    let texts = collect_text_bounds(&shapes);
    let basic_table =
        find_table_rect_for_markers(&shapes, &texts, &["Feature", "Markdown", "Notes"]);
    let basic_table_boundaries = vertical_boundaries_in_table(&shapes, basic_table);
    assert_eq!(
        basic_table_boundaries.len(),
        2,
        "expected 2 vertical separators in basic table"
    );
    let basic_table_edges = [
        basic_table.left(),
        basic_table_boundaries[0],
        basic_table_boundaries[1],
        basic_table.right(),
    ];
    let basic_table_widths = [
        basic_table_edges[1] - basic_table_edges[0],
        basic_table_edges[2] - basic_table_edges[1],
        basic_table_edges[3] - basic_table_edges[2],
    ];
    let basic_min_width = basic_table_widths
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min);
    let basic_max_width = basic_table_widths
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (basic_max_width - basic_min_width) <= 8.0,
        "basic table columns lost balanced distribution: widths={:?}",
        basic_table_widths
    );

    let long_content_table =
        find_table_rect_for_markers(&shapes, &texts, &["Long Column Test", "ID"]);
    let long_content_table_boundaries = vertical_boundaries_in_table(&shapes, long_content_table);
    assert_eq!(
        long_content_table_boundaries.len(),
        2,
        "expected 2 vertical separators in long-content table"
    );
    let long_content_table_edges = [
        long_content_table.left(),
        long_content_table_boundaries[0],
        long_content_table_boundaries[1],
        long_content_table.right(),
    ];
    let long_content_table_widths = [
        long_content_table_edges[1] - long_content_table_edges[0],
        long_content_table_edges[2] - long_content_table_edges[1],
        long_content_table_edges[3] - long_content_table_edges[2],
    ];
    assert!(
        long_content_table_widths[0] >= 40.0 && long_content_table_widths[2] >= 40.0,
        "short side columns collapsed in long-content table: widths={:?}",
        long_content_table_widths
    );
    assert!(
        long_content_table_widths[1] > long_content_table_widths[0]
            && long_content_table_widths[1] > long_content_table_widths[2],
        "middle column should stay dominant for long content: widths={:?}",
        long_content_table_widths
    );
}

#[test]
fn assert_table_preview_width_shrinks_after_resize_with_table_and_code() {
    let markdown = r#"
### Table
| Feature | Status | Notes |
| --- | --- | --- |
| Markdown | ✅ | Full support |
| Mermaid | ✅ | Uses local Mermaid.js |

```rust
fn very_long_line_for_resize_regression() { let x = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"; println!("{x}"); }
```
"#;
    let mut pane = PreviewPane::default();
    pane.update_markdown_sections(markdown, Path::new("/tmp/table_code_resize.md"));

    let ctx = egui::Context::default();
    let widths = [1100.0_f32, 620.0_f32, 420.0_f32];
    for width in widths {
        for _ in 0..2 {
            let mut root_min_rect = egui::Rect::NOTHING;
            let _ = crate::IntegrationUiOps::run(&ctx, raw_input_for_size(width, 500.0), |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    pane.show(ui);
                    root_min_rect = ui.min_rect();
                });
            });
            assert!(
                root_min_rect.width() <= width + 2.0,
                "preview min width should follow resize even with tables: min_rect={}, width={}",
                root_min_rect.width(),
                width
            );
        }
    }
}

#[test]
fn assert_tables_block_preview_width_shrinks_after_resize() {
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fixtures/sample.md"),
    )
    .expect("failed to read sample.md");
    let tables_md = extract_section(&source, "## 5. Tables (GFM)", "## 6. Blockquotes");

    let mut pane = PreviewPane::default();
    pane.update_markdown_sections(&tables_md, Path::new("/tmp/tables_resize.md"));

    let ctx = egui::Context::default();
    let widths = [1200.0_f32, 760.0_f32, 520.0_f32, 380.0_f32];
    for width in widths {
        for _ in 0..2 {
            let mut root_min_rect = egui::Rect::NOTHING;
            let _ = crate::IntegrationUiOps::run(&ctx, raw_input_for_size(width, 900.0), |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    pane.show(ui);
                    root_min_rect = ui.min_rect();
                });
            });
            assert!(
                root_min_rect.width() <= width + 2.0,
                "tables preview min width should follow resize: min_rect={}, width={}",
                root_min_rect.width(),
                width
            );
        }
    }
}
