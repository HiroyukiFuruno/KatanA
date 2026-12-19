use eframe::egui;
use katana_document_viewer::{DocumentViewerCommand, ViewerDocumentFormat};

#[path = "controls_sheet_tabs_logic.rs"]
mod controls_sheet_tabs_logic;

use super::types::DocumentSurface;
use super::worker::DocumentWorkerCommand;
use controls_sheet_tabs_logic::SheetTabLabelOps;

/* WHY: The horizontal scrollbar and sheet buttons need separate vertical space.
 * A 32px rail lets the scrollbar paint over long labels at the viewport edge. */
const SHEET_TAB_RAIL_HEIGHT: f32 = 44.0;

pub(super) const fn sheet_tab_rail_height(format: ViewerDocumentFormat) -> f32 {
    match format {
        ViewerDocumentFormat::Xlsx => SHEET_TAB_RAIL_HEIGHT,
        _ => 0.0,
    }
}

pub(super) fn show_sheet_tabs(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    frame: &katana_document_viewer::DocumentFrame,
) {
    if frame.format != ViewerDocumentFormat::Xlsx {
        return;
    }
    egui::ScrollArea::horizontal()
        .id_salt(("document-sheet-tabs", surface.generation))
        .max_height(SHEET_TAB_RAIL_HEIGHT)
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                for (index, label) in
                    SheetTabLabelOps::labels(frame.surface.item_labels(), frame.state.item_count)
                {
                    let selected = index == frame.state.active_index;
                    let response =
                        ui.add(egui::Button::selectable(selected, label).frame_when_inactive(true));
                    log_pointer(ui, index, &response);
                    if response.clicked() {
                        surface.queue(DocumentWorkerCommand::Viewer(
                            DocumentViewerCommand::JumpTo(index),
                        ));
                    }
                }
            });
        });
}

fn log_pointer(ui: &egui::Ui, index: usize, response: &egui::Response) {
    if ui.input(|input| input.pointer.any_pressed() || input.pointer.any_released()) {
        crate::debug_log::DebugLog::write(
            "sheet_tab_pointer",
            format_args!(
                "index={index} enabled={} rect={:?} clip={:?} pointer={:?} hovered={} contains_pointer={} clicked={} id={:?} dragged_id={:?} down_on={} hit={:?}",
                response.enabled(),
                response.rect,
                ui.clip_rect(),
                ui.input(|input| input.pointer.hover_pos()),
                response.hovered(),
                response.contains_pointer(),
                response.clicked(),
                response.id,
                ui.ctx().dragged_id(),
                response.is_pointer_button_down_on(),
                ui.ctx()
                    .interaction_snapshot(|state| (state.clicked, state.hovered.clone())),
            ),
        );
    }
}
#[cfg(test)]
#[path = "controls_sheet_tabs_tests.rs"]
mod tests;
