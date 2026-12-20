use super::*;
fn editor_preview_bounds(
    ctx: &crate::test_ui::Context,
    app: &mut KatanaApp,
    active: &Path,
    total_height: f32,
) -> Rect {
    let mut preview_state = None;

    for _ in 0..SETTLE_FRAMES {
        let _ = ctx.run_ui(test_input(egui::vec2(FRAME_SIZE.x, total_height)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(
                    &egui_ctx,
                    app,
                    PaneOrder::EditorFirst,
                )
                .show(ui);
                preview_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(active),
                        "preview_panel_v_bottom",
                    )),
                );
            });
        });
    }

    preview_state.expect("preview panel rect").outer_rect
}
#[test]
fn vertical_split_editor_has_sufficient_height_for_scrolling() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/vsplit_scroll.md");
    let mut app = app_with_long_preview_doc(&active);
    let total_height = 800.0_f32;
    let preview_rect = editor_preview_bounds(&ctx, &mut app, &active, total_height);

    let editor_height = total_height - preview_rect.height();
    let min_editor_ratio = 0.30;

    assert!(
        editor_height >= total_height * min_editor_ratio,
        "Editor panel in vertical split must have at least {:.0}% of total height for scrolling. \
             Got editor_height={editor_height:.1}, preview_height={:.1}, total={total_height:.1}",
        min_editor_ratio * 100.0,
        preview_rect.height(),
    );
}

#[test]
fn vertical_split_editor_to_preview_scroll_sync() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/vsplit_sync_e2p.md");
    let mut app = app_with_long_preview_doc(&active);

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 5);

    app.state.scroll.logical_position.progress = 0.5;
    app.state.scroll.source = ScrollSource::Editor;

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 3);

    assert_eq!(
        app.state.scroll.source,
        ScrollSource::Neither,
        "Editor→Preview sync must settle to Neither after consumption. \
             Got {:?}, fraction={:.4}",
        app.state.scroll.source,
        app.state.scroll.logical_position.progress,
    );
}

#[test]
fn horizontal_split_editor_to_preview_scroll_sync() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/hsplit_sync_e2p.md");
    let mut app = app_with_long_preview_doc(&active);

    render_horizontal_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 5);

    app.state.scroll.logical_position.progress = 0.5;
    app.state.scroll.source = ScrollSource::Editor;

    render_horizontal_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 3);

    assert_eq!(
        app.state.scroll.source,
        ScrollSource::Neither,
        "Editor→Preview sync must settle to Neither in horizontal split. \
             Got {:?}, fraction={:.4}",
        app.state.scroll.source,
        app.state.scroll.logical_position.progress,
    );
}

#[test]
fn vertical_split_editor_to_preview_scroll_sync_after_swap() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/vsplit_sync_swap.md");
    let mut app = app_with_long_preview_doc(&active);

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::PreviewFirst, 5);

    app.state.scroll.logical_position.progress = 0.5;
    app.state.scroll.source = ScrollSource::Editor;

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::PreviewFirst, 3);

    assert_eq!(
        app.state.scroll.source,
        ScrollSource::Neither,
        "Editor→Preview sync must settle to Neither after order swap. \
             Got {:?}, fraction={:.4}",
        app.state.scroll.source,
        app.state.scroll.logical_position.progress,
    );
}

#[test]
fn vertical_split_preview_to_editor_scroll_sync() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/vsplit_sync_p2e.md");
    let mut app = app_with_long_preview_doc(&active);

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 5);

    app.state.scroll.logical_position.progress = 0.5;
    app.state.scroll.source = ScrollSource::Preview;

    render_vertical_split_frames(&ctx, &mut app, PaneOrder::EditorFirst, 3);

    assert_eq!(
        app.state.scroll.source,
        ScrollSource::Neither,
        "Preview→Editor sync must settle to Neither in vertical split. \
             Got {:?}, fraction={:.4}",
        app.state.scroll.source,
        app.state.scroll.logical_position.progress,
    );
}
