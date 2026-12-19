use super::*;
pub(super) fn render_horizontal_split_frame(
    ctx: &crate::test_ui::Context,
    app: &mut KatanaApp,
    path: &Path,
) -> PanelState {
    let mut preview_state = None;
    let _ = ctx.run_ui(test_input(FRAME_SIZE), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let egui_ctx = ui.ctx().clone();
            crate::views::layout::split::HorizontalSplit::new(
                &egui_ctx,
                app,
                PaneOrder::EditorFirst,
            )
            .show(ui);
            preview_state = PanelState::load(
                ui.ctx(),
                ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                    Some(path),
                    "preview_panel_h_right",
                )),
            );
        });
    });
    preview_state.expect("preview panel rect")
}

pub(super) fn render_vertical_split_frames(
    ctx: &crate::test_ui::Context,
    app: &mut KatanaApp,
    order: PaneOrder,
    frames: usize,
) {
    for _ in 0..frames {
        let _ = ctx.run_ui(test_input(FRAME_SIZE), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                crate::views::layout::split::VerticalSplit::new(&egui_ctx, app, order).show(ui);
            });
        });
    }
}

pub(super) fn render_horizontal_split_frames(
    ctx: &crate::test_ui::Context,
    app: &mut KatanaApp,
    order: PaneOrder,
    frames: usize,
) {
    for _ in 0..frames {
        let _ = ctx.run_ui(test_input(FRAME_SIZE), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                crate::views::layout::split::HorizontalSplit::new(&egui_ctx, app, order).show(ui);
            });
        });
    }
}

pub(super) fn render_horizontal_preview(
    ctx: &crate::test_ui::Context,
    app: &mut KatanaApp,
    path: &Path,
    size: egui::Vec2,
) -> (crate::test_ui::Output, Rect) {
    let mut preview_state = None;
    let output = ctx.run_ui(test_input(size), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let egui_ctx = ui.ctx().clone();
            crate::views::layout::split::HorizontalSplit::new(
                &egui_ctx,
                app,
                PaneOrder::EditorFirst,
            )
            .show(ui);
            preview_state = PanelState::load(
                ui.ctx(),
                ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                    Some(path),
                    "preview_panel_h_right",
                )),
            );
        });
    });
    let preview_rect = preview_state.expect("preview panel rect").outer_rect;
    (output, preview_rect)
}
