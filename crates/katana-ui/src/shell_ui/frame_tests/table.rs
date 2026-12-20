use super::*;
/// Ratchet Bug regression: set_min_width inside ScrollArea pushes parent panel wider each frame.
/// This test runs 10 frames with a table and asserts width stays stable.
#[test]
fn horizontal_split_width_stays_stable_with_table_content_multi_frame() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/table_ratchet.md");
    let mut app = app_with_preview_doc(&active, RATCHET_TABLE);
    /* WHY: Run first frame to establish initial state */
    let initial_width = render_horizontal_split_frame(&ctx, &mut app, &active)
        .outer_rect
        .width();
    println!("frame 0: width={initial_width}");
    /* WHY: Run 9 more frames - width must remain stable (no ratchet). */
    for frame_idx in 1..=9 {
        let current_width = render_horizontal_split_frame(&ctx, &mut app, &active)
            .outer_rect
            .width();

        println!(
            "frame {frame_idx}: width={current_width} (delta={})",
            current_width - initial_width
        );
        assert!(
            (current_width - initial_width).abs() <= 20.0,
            "Ratchet Bug: preview panel width drifted on frame {frame_idx}. \
                 initial={initial_width}, current={current_width}",
        );
    }
}

const TABLE: &str = concat!(
    "# Table Resize\n\n",
    "| Feature | Status | Notes |\n",
    "|---------|--------|-------|\n",
    "| Markdown | OK | Full support |\n",
    "| Mermaid | OK | Uses local Mermaid.js |\n",
    "| PlantUML | OK | Requires jar |\n",
    "| Drawio | OK | Pure Rust |\n\n",
    "## Tail\n\n",
    "Body text that should never force the preview panel wider than the split container.\n"
);

fn force_narrow(ui: &egui::Ui, active: &Path) {
    let panel_id = PreviewLogicOps::preview_panel_id(Some(active), "preview_panel_h_right");
    ui.ctx().data_mut(|data| {
        data.insert_persisted(
            ui.scope_id().with(panel_id),
            egui::containers::panel::PanelState {
                outer_rect: Rect::from_min_size(pos2(0.0, 0.0), NARROW_SIZE),
            },
        );
    });
}
fn narrow_rect(ctx: &crate::test_ui::Context, app: &mut KatanaApp, active: &Path) -> Rect {
    let mut narrow_state = None;
    for _ in 0..SETTLE_FRAMES {
        let _ = ctx.run_ui(test_input(FRAME_SIZE), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                force_narrow(ui, active);
                crate::views::layout::split::HorizontalSplit::new(
                    &egui_ctx,
                    app,
                    PaneOrder::EditorFirst,
                )
                .show(ui);
                narrow_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(active),
                        "preview_panel_h_right",
                    )),
                );
            });
        });
    }

    narrow_state
        .expect("preview panel rect after forced narrow frame")
        .outer_rect
}
#[test]
fn horizontal_split_width_shrinks_after_resize_with_table_content() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/table_resize.md");
    let mut app = app_with_preview_doc(&active, TABLE);
    let mut wide_rect = Rect::NOTHING;
    for _ in 0..SETTLE_FRAMES {
        wide_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;
    }
    let narrow_rect = narrow_rect(&ctx, &mut app, &active);
    assert!(
        narrow_rect.width() < wide_rect.width() - 200.0,
        "horizontal split must honor a manually shrunken panel state, wide={} narrow={}",
        wide_rect.width(),
        narrow_rect.width()
    );
    assert!(
        narrow_rect.width() <= 400.0,
        "narrow preview should remain compact after a forced shrink, got {}",
        narrow_rect.width()
    );
}

const RATCHET_TABLE: &str = concat!(
    "# Table Test\n\n",
    "| Header A | Header B | Header C |\n",
    "|----------|----------|----------|\n",
    "| Cell 1   | Cell 2   | Cell 3   |\n",
    "| Cell 4   | Cell 5   | Cell 6   |\n",
    "| Cell 7   | Cell 8   | Cell 9   |\n\n",
    "Some text after the table.\n"
);

const NARROW_SIZE: egui::Vec2 = egui::vec2(300., 800.);
