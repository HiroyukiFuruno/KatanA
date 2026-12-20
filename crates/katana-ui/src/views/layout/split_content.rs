use crate::app::preview::PreviewOps;
use crate::shell::KatanaApp;
use crate::views::panels::editor::EditorContent;
use crate::views::panels::preview::PreviewContent;
use egui::containers::panel::PanelState;
use katana_platform::SplitDirection;
use std::path::PathBuf;
const LAYOUT_RATCHET_THRESHOLD: f32 = 0.5;

pub(super) fn render(
    ui: &mut egui::Ui,
    app: &mut KatanaApp,
    panel: egui::Panel,
    id: egui::Id,
    path: Option<PathBuf>,
    direction: SplitDirection,
) {
    let panel_state_id = ui.scope_id().with(id);
    let previous = PanelState::load(ui.ctx(), panel_state_id);
    let scroll_sync = app.state.scroll.sync_override.unwrap_or(
        app.state
            .config
            .settings
            .settings()
            .behavior
            .scroll_sync_enabled,
    );
    panel.frame(egui::Frame::NONE).show_inside(ui, |ui| {
        if let Some(path) = path {
            preview(ui, app, path, scroll_sync);
        }
    });
    restore_size(ui, panel_state_id, previous, direction);
    editor(ui, app, scroll_sync);
}
fn preview(ui: &mut egui::Ui, app: &mut KatanaApp, path: PathBuf, scroll_sync: bool) {
    let pane = KatanaApp::get_preview_pane(&mut app.tab_previews, path);
    let preview_rect = ui.max_rect();
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(preview_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                PreviewContent::new(
                    pane,
                    app.state.document.active_document(),
                    &mut app.state.scroll,
                    &mut app.pending_action,
                    scroll_sync,
                    Some(app.state.search.doc_search.query.clone()),
                    Some(app.state.search.doc_search_active_index),
                )
                .show(ui)
            })
        },
    );
}
fn editor(ui: &mut egui::Ui, app: &mut KatanaApp, scroll_sync: bool) {
    egui::CentralPanel::default()
        .frame(egui::Frame::central_panel(&ui.ctx().global_style()).inner_margin(0.0))
        .show_inside(ui, |ui| {
            EditorContent::new(
                app.state.document.active_document(),
                app.state
                    .workspace
                    .data
                    .as_ref()
                    .map(|ws| ws.root.as_path()),
                &mut app.state.scroll,
                &mut app.pending_action,
                scroll_sync,
                &app.state.search.doc_search_matches,
                app.state.search.doc_search_active_index,
                &mut app.editor_cursor_range,
                app.pending_editor_cursor.take(),
                app.state
                    .document
                    .active_document()
                    .map(|doc| app.state.diagnostics.get_file_diagnostics(&doc.path))
                    .unwrap_or(&[]),
            )
            .show(ui);
        });
}
fn restore_size(
    ui: &egui::Ui,
    panel_state_id: egui::Id,
    previous: Option<PanelState>,
    direction: SplitDirection,
) {
    let Some(prev) = previous else {
        return;
    };
    let Some(curr) = PanelState::load(ui.ctx(), panel_state_id) else {
        return;
    };
    if ui.ctx().input(|i| i.pointer.primary_down()) {
        return;
    }
    let mut size = curr.outer_rect.size();
    let prior = prev.outer_rect.size();
    /* WHY: ドラッグ操作がないときはプレビュー内の表などによる分割幅の拡大だけを戻す。 */
    match direction {
        SplitDirection::Horizontal if size.x > prior.x + LAYOUT_RATCHET_THRESHOLD => {
            size.x = prior.x
        }
        SplitDirection::Vertical if size.y > prior.y + LAYOUT_RATCHET_THRESHOLD => size.y = prior.y,
        _ => return,
    }
    let outer_rect = egui::Rect::from_min_size(curr.outer_rect.min, size);
    ui.ctx()
        .data_mut(|data| data.insert_persisted(panel_state_id, PanelState { outer_rect }));
}
