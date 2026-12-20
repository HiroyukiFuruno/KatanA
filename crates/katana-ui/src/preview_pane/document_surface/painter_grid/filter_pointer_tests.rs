use eframe::egui;
use katana_document_viewer::{
    DocumentSurfaceCommand, SpreadsheetAutoFilterArtifact, SpreadsheetCoordinate,
    SpreadsheetFilterColumnArtifact, SpreadsheetFilterCommand, SpreadsheetFilterRange,
    SpreadsheetFrameMetadata,
};

const TEST_VIEWPORT: egui::Vec2 = egui::vec2(300.0, 200.0);
const FILTER_SHEET: usize = 0;
const FILTER_COLUMN: usize = 0;
const FILTER_LIMIT: usize = 512;

fn metadata() -> SpreadsheetFrameMetadata {
    SpreadsheetFrameMetadata {
        sheet_index: FILTER_SHEET,
        visible_row_count: 1,
        auto_filter: Some(SpreadsheetAutoFilterArtifact {
            range: SpreadsheetFilterRange {
                start: SpreadsheetCoordinate::new(0, 0),
                end: SpreadsheetCoordinate::new(0, 0),
            },
            columns: vec![SpreadsheetFilterColumnArtifact {
                column: FILTER_COLUMN,
                criteria: Vec::new(),
                candidates: Vec::new(),
            }],
            filtered_out_rows: Vec::new(),
            diagnostics: Vec::new(),
        }),
    }
}

fn pointer_input(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn filter_header_click_does_not_select_a_grid_cell() {
    let context = crate::test_ui::Context::default();
    let grid = super::super::painter_tests::grid_surface();
    let mut filter_state =
        super::super::spreadsheet_filter_controls::SpreadsheetFilterUiState::default();
    filter_state.update_metadata(Some(metadata()), None);
    let pointer = egui::pos2(120.0, 20.0);
    let input = |events| egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, TEST_VIEWPORT)),
        events,
        ..Default::default()
    };
    let clicked_commands = run_pointer_events(&context, &grid, &mut filter_state, pointer, input);
    let (grid_commands, filter_commands, expected_resize) =
        clicked_commands.expect("filter header click must request candidates");
    assert_eq!(
        filter_commands,
        vec![SpreadsheetFilterCommand::Candidates {
            sheet_index: FILTER_SHEET,
            column: FILTER_COLUMN,
            limit: FILTER_LIMIT,
        }]
    );
    assert_eq!(grid_commands, vec![expected_resize.expect("grid viewport")]);
}

type ClickedCommands = (
    Vec<DocumentSurfaceCommand>,
    Vec<SpreadsheetFilterCommand>,
    Option<DocumentSurfaceCommand>,
);
fn run_pointer_events(
    context: &crate::test_ui::Context,
    grid: &katana_document_viewer::DocumentGridSurfaceFrame,
    filter_state: &mut super::super::spreadsheet_filter_controls::SpreadsheetFilterUiState,
    pointer: egui::Pos2,
    input: impl Fn(Vec<egui::Event>) -> egui::RawInput,
) -> Option<ClickedCommands> {
    let mut clicked_commands = None;
    for events in [
        vec![egui::Event::PointerMoved(pointer)],
        vec![pointer_input(pointer, true)],
        vec![pointer_input(pointer, false)],
    ] {
        if let Some(result) = run_pointer_event(context, grid, filter_state, input(events)) {
            clicked_commands = Some(result);
        }
    }
    clicked_commands
}

fn run_pointer_event(
    context: &crate::test_ui::Context,
    grid: &katana_document_viewer::DocumentGridSurfaceFrame,
    filter_state: &mut super::super::spreadsheet_filter_controls::SpreadsheetFilterUiState,
    raw_input: egui::RawInput,
) -> Option<ClickedCommands> {
    let mut grid_commands = Vec::new();
    let mut filter_commands = Vec::new();
    let mut expected_resize = None;
    context.run_ui(raw_input, |ui| {
        let (rect, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
        expected_resize = Some(super::resize_command(rect));
        grid_commands = super::commands(ui, rect, &response, grid);
        filter_commands =
            super::super::spreadsheet_filter_controls::show(ui, rect, grid, filter_state);
    });
    (!filter_commands.is_empty()).then_some((grid_commands, filter_commands, expected_resize))
}
