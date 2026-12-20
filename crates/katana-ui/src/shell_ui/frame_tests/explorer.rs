use super::*;
fn draw_entry(ui: &mut egui::Ui) {
    let path = std::path::PathBuf::from("/tmp/CHANGELOG.md");
    let entry = TreeEntry::File { path: path.clone() };
    let mut action = AppAction::None;
    let mut expanded_directories = std::collections::HashSet::new();

    let mut render_ctx = TreeRenderContext {
        action: &mut action,
        depth: 0,
        active_path: Some(path.as_path()),
        filter_set: None,
        expanded_directories: &mut expanded_directories,
        disable_context_menu: false,
        is_flat_view: false,
        ws_root: None,
        tab_groups: None,
        show_vertical_line: false,
    };
    crate::views::panels::explorer::file_entry::FileEntryNode::new(&entry, &path, &mut render_ctx)
        .show(ui);
}
#[test]
fn active_file_highlight_is_painted_before_text() {
    let ctx = test_context();
    let output = ctx.run_ui(test_input(egui::vec2(320.0, 200.0)), |ctx| {
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.ctx().global_style()).inner_margin(0.0))
            .show(ctx, draw_entry);
    });

    let shapes = flatten_shapes(output.shapes.iter());
    assert_order(&shapes, ctx.global_style().visuals.selection.bg_fill);
}
fn assert_order(shapes: &[&egui::epaint::Shape], bg: egui::Color32) {
    let highlight_idx = shapes.iter().position(|shape| {
        matches!(
            shape,
            egui::epaint::Shape::Rect(rect)
                if rect.fill == bg
        )
    });
    let text_idx = shapes.iter().position(|shape| {
        matches!(
            shape,
            egui::epaint::Shape::Text(text)
                if text.galley.job.text.contains("CHANGELOG.md")
        )
    });

    let highlight_idx = highlight_idx.expect("active row highlight was not painted");
    let text_idx = text_idx.expect("active row label text was not painted");

    assert!(
        highlight_idx < text_idx,
        "active row background must be behind its text, got rect index {highlight_idx} and text index {text_idx}"
    );
}
