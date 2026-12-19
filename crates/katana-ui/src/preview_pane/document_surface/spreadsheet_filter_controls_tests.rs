use super::{SpreadsheetFilterUiState, selected_filter_values};
use eframe::egui;
use katana_document_viewer::{
    SpreadsheetAutoFilterArtifact, SpreadsheetCoordinate, SpreadsheetFilterColumnArtifact,
    SpreadsheetFilterCriterion, SpreadsheetFilterEvent, SpreadsheetFilterRange,
    SpreadsheetFrameMetadata,
};

fn metadata(
    sheet_index: usize,
    criteria: Vec<SpreadsheetFilterCriterion>,
) -> SpreadsheetFrameMetadata {
    metadata_for_column(sheet_index, 1, criteria)
}

fn metadata_for_column(
    sheet_index: usize,
    column: usize,
    criteria: Vec<SpreadsheetFilterCriterion>,
) -> SpreadsheetFrameMetadata {
    SpreadsheetFrameMetadata {
        sheet_index,
        visible_row_count: 2,
        auto_filter: Some(SpreadsheetAutoFilterArtifact {
            range: SpreadsheetFilterRange {
                start: SpreadsheetCoordinate::new(0, 0),
                end: SpreadsheetCoordinate::new(2, 2),
            },
            columns: vec![SpreadsheetFilterColumnArtifact {
                column,
                criteria,
                candidates: vec!["North".into(), "South".into()],
            }],
            filtered_out_rows: Vec::new(),
            diagnostics: Vec::new(),
        }),
    }
}

#[path = "spreadsheet_filter_criteria_tests.rs"]
mod criteria_tests;
fn pointer_input(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn header_frame(events: Vec<egui::Event>) -> egui::RawInput {
    const FRAME: egui::Vec2 = egui::vec2(300.0, 200.0);
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME)),
        events,
        ..Default::default()
    }
}
fn requested_candidates(command: &katana_document_viewer::SpreadsheetFilterCommand) -> bool {
    const REQUEST_LIMIT: usize = 512;
    matches!(
        command,
        katana_document_viewer::SpreadsheetFilterCommand::Candidates {
            sheet_index: 0,
            column: 0,
            limit: REQUEST_LIMIT,
        }
    )
}
#[test]
fn header_input_requests_candidates_for_an_eligible_filter_column() {
    let context = crate::test_ui::Context::default();
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(Some(metadata(0, Vec::new())), None);
    let grid = super::super::painter_tests::grid_surface();
    let pointer = egui::pos2(120.0, 20.0);
    for events in [
        vec![egui::Event::PointerMoved(pointer)],
        vec![pointer_input(pointer, true)],
        vec![pointer_input(pointer, false)],
    ] {
        let mut commands = Vec::new();
        context.run_ui(header_frame(events), |ui| {
            commands = super::show(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0)),
                &grid,
                &mut state,
            );
        });
        if commands.iter().any(requested_candidates) {
            return;
        }
    }

    panic!("eligible header click did not request candidates");
}

#[path = "spreadsheet_filter_controls_ui_tests.rs"]
mod ui_tests;

#[path = "spreadsheet_filter_controls_scroll_tests.rs"]
mod scroll_tests;
