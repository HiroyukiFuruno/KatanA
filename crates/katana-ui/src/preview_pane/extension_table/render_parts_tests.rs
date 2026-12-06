use super::*;
use egui::{Context, RawInput, pos2, vec2};

const TEST_UI_EDGE: f32 = 200.0;
const TEST_COLUMN_WIDTH: f32 = 100.0;

fn test_ui(ctx: &Context, id: &str) -> egui::Ui {
    let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(TEST_UI_EDGE, TEST_UI_EDGE));
    egui::Ui::new(
        ctx.clone(),
        egui::Id::new(id),
        egui::UiBuilder::new().max_rect(rect),
    )
}

fn header_table(columns: usize) -> Table<'static> {
    Table {
        header: (0..columns).map(|_| Vec::new()).collect(),
        rows: vec![],
    }
}

#[test]
fn test_header_bottom_y_capture() {
    let ctx = Context::default();
    crate::test_ui::TestUiOps::run(&ctx, RawInput::default(), |ctx| {
        let mut ui = test_ui(ctx, "test");
        let mut boundaries = vec![];
        let mut h_bounds = None;
        let mut render_cell = |_ui: &mut egui::Ui, _cache: &mut CommonMarkCache, _items: &[_]| {};
        let mut context = RowRenderContext {
            cache: &mut CommonMarkCache::default(),
            alignments: &[Alignment::None],
            col_alloc_width: &[TEST_COLUMN_WIDTH],
            num_cols: 1,
            render_cell: &mut render_cell,
        };
        let table_data = header_table(1);

        egui::Grid::new("test_grid").show(&mut ui, |ui| {
            KatanaTableRendererParts::render_header(
                ui,
                &table_data,
                &mut context,
                &mut boundaries,
                &mut h_bounds,
            );
        });

        assert!(h_bounds.is_some());
    });
}

#[test]
fn header_does_not_render_cells_past_available_widths() {
    let ctx = Context::default();
    crate::test_ui::TestUiOps::run(&ctx, RawInput::default(), |ctx| {
        let mut ui = test_ui(ctx, "header_missing");
        let mut render_count = 0;
        let mut render_cell =
            |_ui: &mut egui::Ui, _cache: &mut CommonMarkCache, _items: &[_]| render_count += 1;
        let mut context = RowRenderContext {
            cache: &mut CommonMarkCache::default(),
            alignments: &[],
            col_alloc_width: &[],
            num_cols: 2,
            render_cell: &mut render_cell,
        };
        let table = header_table(2);
        let mut bounds = None;
        KatanaTableRendererParts::render_header(
            &mut ui,
            &table,
            &mut context,
            &mut Vec::new(),
            &mut bounds,
        );
        assert_eq!(render_count, 0);
        let (top, bottom) = bounds.expect("header bounds");
        assert_eq!(
            top, bottom,
            "width shortage must not allocate an empty cell"
        );
    });
}

#[test]
fn body_uses_empty_label_for_cells_without_column_width() {
    let ctx = Context::default();
    crate::test_ui::TestUiOps::run(&ctx, RawInput::default(), |ctx| {
        let mut ui = test_ui(ctx, "body_missing");
        let mut render_count = 0;
        let mut render_cell =
            |_ui: &mut egui::Ui, _cache: &mut CommonMarkCache, _items: &[_]| render_count += 1;
        let mut context = RowRenderContext {
            cache: &mut CommonMarkCache::default(),
            alignments: &[Alignment::None],
            col_alloc_width: &[],
            num_cols: 1,
            render_cell: &mut render_cell,
        };
        let table = Table {
            header: vec![],
            rows: vec![vec![vec![]]],
        };
        let mut row_bounds = Vec::new();
        KatanaTableRendererParts::render_body(&mut ui, &table, &mut context, &mut row_bounds);
        assert_eq!(render_count, 0);
        assert_eq!(row_bounds.len(), 1);
    });
}
