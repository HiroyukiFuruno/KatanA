use super::*;

fn seed_panel(ui: &egui::Ui, stale: &Path, key: &'static str, size: egui::Vec2) {
    let id = ui
        .scope_id()
        .with(PreviewLogicOps::preview_panel_id(Some(stale), key));
    ui.ctx().data_mut(|data| {
        data.insert_persisted(
            id,
            PanelState {
                outer_rect: Rect::from_min_size(pos2(0., 0.), size),
            },
        )
    });
}
fn first_split(horizontal: bool) -> Rect {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/active.md");
    let stale = PathBuf::from("/tmp/stale.md");
    let mut app = app_with_preview_doc(&active, "Body");
    let mut preview_state = None;

    let _ = ctx.run_ui(test_input(FRAME_SIZE), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let key = draw_split(ui, &mut app, &stale, horizontal);
            preview_state = PanelState::load(
                ui.ctx(),
                ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                    Some(active.as_path()),
                    key,
                )),
            );
        });
    });
    preview_state.expect("preview panel rect").outer_rect
}
#[test]
fn new_horizontal_split_starts_at_half_width_even_if_another_tab_has_panel_state() {
    let preview_rect = first_split(true);
    assert!(
        preview_rect.width() >= 500.0 && preview_rect.width() <= 650.0,
        "fresh horizontal split must ignore stale panel state and stay in a sane range, got {}",
        preview_rect.width()
    );
}

#[test]
fn new_vertical_split_starts_at_half_height_even_if_another_tab_has_panel_state() {
    let preview_rect = first_split(false);
    assert!(
        preview_rect.height() >= 50.0 && preview_rect.height() <= 500.0,
        "fresh vertical split must ignore stale panel state and stay in a sane range, got {}",
        preview_rect.height()
    );
}

fn draw_split(
    ui: &mut egui::Ui,
    app: &mut KatanaApp,
    stale: &Path,
    horizontal: bool,
) -> &'static str {
    const SHORT: egui::Vec2 = egui::vec2(1200., 180.);
    const NARROW: egui::Vec2 = egui::vec2(240., 800.);
    use crate::views::layout::split::{HorizontalSplit, VerticalSplit};
    let egui_ctx = ui.ctx().clone();

    if horizontal {
        let key = "preview_panel_h_right";
        seed_panel(ui, stale, key, NARROW);
        HorizontalSplit::new(&egui_ctx, app, PaneOrder::EditorFirst).show(ui);
        key
    } else {
        let key = "preview_panel_v_bottom";
        seed_panel(ui, stale, key, SHORT);
        VerticalSplit::new(&egui_ctx, app, PaneOrder::EditorFirst).show(ui);
        key
    }
}
