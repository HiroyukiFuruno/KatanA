use super::*;

const ZERO_COORDINATE: f32 = 4.0;
const DASH_LENGTH: f32 = 6.0;
const GAP_LENGTH: f32 = 3.0;
const OFFSCREEN_COORDINATE: f32 = 400.0;
const OFFSCREEN_SIZE: f32 = 10.0;

#[test]
fn zero_length_and_offscreen_segments_emit_nothing() {
    assert_zero_length_is_empty();
    assert_offscreen_is_empty();
}

fn assert_zero_length_is_empty() {
    let context = crate::test_ui::Context::default();
    let zero_length = context.run_ui(egui::RawInput::default(), |ui| {
        emit_pattern(
            ui.painter(),
            egui::pos2(ZERO_COORDINATE, ZERO_COORDINATE),
            egui::pos2(ZERO_COORDINATE, ZERO_COORDINATE),
            &[DASH_LENGTH, GAP_LENGTH],
            egui::Stroke::new(1.0, egui::Color32::default()),
            false,
        );
    });
    assert!(zero_length.shapes.is_empty());
}

fn assert_offscreen_is_empty() {
    let grid = super::super::super::painter_tests::grid_surface();
    let prepared = PreparedGridBorders {
        cells: vec![PreparedCellBorders {
            coordinate: DocumentGridCoordinate { row: 0, column: 0 },
            left: Some(side("solid", "#112233")),
            right: None,
            top: None,
            bottom: None,
        }],
    };
    let offscreen = crate::test_ui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        paint_prepared(
            ui,
            egui::Rect::from_min_size(
                egui::pos2(OFFSCREEN_COORDINATE, OFFSCREEN_COORDINATE),
                egui::vec2(OFFSCREEN_SIZE, OFFSCREEN_SIZE),
            ),
            &grid,
            &prepared,
        )
        .expect("offscreen paint");
    });
    assert!(offscreen.shapes.is_empty());
}

#[test]
fn coordinate_mismatch_is_rejected_before_paint() {
    let context = crate::test_ui::Context::default();
    let grid = super::super::super::painter_tests::grid_surface();
    let prepared = PreparedGridBorders {
        cells: vec![PreparedCellBorders {
            coordinate: DocumentGridCoordinate { row: 1, column: 1 },
            left: None,
            right: None,
            top: None,
            bottom: None,
        }],
    };
    context.run_ui(egui::RawInput::default(), |ui| {
        assert!(paint_prepared(ui, egui::Rect::EVERYTHING, &grid, &prepared).is_err());
    });
}
