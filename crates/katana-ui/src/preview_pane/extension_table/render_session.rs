use egui::{Ui, layers::ShapeIdx};
use egui_commonmark::{CommonMarkCache, EventIteratorItem, Table};
use pulldown_cmark::Alignment;

use super::decorations::KatanaTableDecorations;
use super::layout::{ITEM_SPACING, TableLayout, TableLayoutCalculator};
use super::render_parts::KatanaTableRendererParts;

const DEFAULT_MARGIN: i8 = 10;
const MIN_COL_WIDTH: f32 = 10.0;
const TABLE_OUTER_MARGIN: f32 = 6.0;
struct GridResult {
    header_shape: Option<ShapeIdx>,
    header_bounds: Option<(f32, f32)>,
    boundaries: Vec<f32>,
    row_shapes: Vec<(usize, ShapeIdx)>,
    row_bounds: Vec<(f32, f32)>,
}
pub(crate) struct TableRenderSession<'a, 'e> {
    cache: &'a mut CommonMarkCache,
    table: Table<'e>,
    alignments: &'a [Alignment],
    render_cell: &'a mut dyn FnMut(&mut Ui, &mut CommonMarkCache, &[EventIteratorItem<'e>]),
    layout: TableLayout,
    table_id: egui::Id,
}
impl<'a, 'e> TableRenderSession<'a, 'e> {
    pub(crate) fn new(
        ui: &Ui,
        cache: &'a mut CommonMarkCache,
        table: Table<'e>,
        alignments: &'a [Alignment],
        max_width: f32,
        render_cell: &'a mut dyn FnMut(&mut Ui, &mut CommonMarkCache, &[EventIteratorItem<'e>]),
        table_id: egui::Id,
    ) -> Self {
        let layout = TableLayoutCalculator::calculate(ui, &table, max_width);
        Self {
            cache,
            table,
            alignments,
            render_cell,
            layout,
            table_id,
        }
    }
    pub(crate) fn render(mut self, ui: &mut Ui) -> egui::Response {
        let cursor = ui.next_widget_position();
        let rect = egui::Rect::from_min_max(
            cursor,
            egui::pos2(
                cursor.x + self.layout.available_width,
                ui.max_rect().max.y.max(cursor.y + 1.0),
            ),
        );
        /* WHY: 外側の横レイアウトでも余白を縦方向に加えるため top_down を使う。 */
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
            |ui| self.render_scope(ui),
        )
        .inner
    }
    fn render_scope(&mut self, ui: &mut Ui) -> egui::Response {
        ui.add_space(TABLE_OUTER_MARGIN);
        ui.set_max_width(self.layout.available_width);
        let response = self.render_scroll(ui);
        ui.add_space(TABLE_OUTER_MARGIN);
        response
    }

    fn render_scroll(&mut self, ui: &mut Ui) -> egui::Response {
        /* WHY: 既定のスクロールフェードで黒い枠が現れるのを防ぐ。 */
        ui.spacing_mut().scroll.fade.strength = 0.0;
        ui.spacing_mut().scroll.fade.size = 0.0;
        let id = self.table_id;
        let output = egui::ScrollArea::horizontal()
            .id_salt(id.with("scroll"))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, true])
            .min_scrolled_width(0.0)
            .show(ui, |ui| {
                ui.set_max_width(self.layout.table_width);
                self.render_frame(ui)
            });
        self.clamp_response(ui, output.inner)
    }

    fn clamp_response(&self, ui: &Ui, mut response: egui::Response) -> egui::Response {
        /* WHY: 通常幅は装飾と同じ枠座標を保ち、幅超過時のみ表示範囲に収める。 */
        let visible = ui.clip_rect();
        if response.rect.width() > visible.width() {
            response.rect = egui::Rect::from_min_size(
                response.rect.min,
                egui::vec2(visible.width(), response.rect.height()),
            );
        }
        response
    }

    fn render_frame(&mut self, ui: &mut Ui) -> egui::Response {
        let margin = egui::Margin {
            left: DEFAULT_MARGIN,
            right: DEFAULT_MARGIN,
            top: 0,
            bottom: 0,
        };
        let frame = egui::Frame::NONE
            .inner_margin(margin)
            .show(ui, |ui| self.render_grid(ui));
        let grid = frame.inner;
        let mut response = frame.response;
        TableLayoutCalculator::align_frame_to_columns(
            &mut response.rect,
            &self.layout.column_widths,
            &grid.boundaries,
            ITEM_SPACING,
        );
        KatanaTableDecorations::draw_decorations(
            ui,
            response.rect,
            grid.header_shape,
            grid.header_bounds,
            &grid.boundaries,
            self.table.rows.len(),
            &grid.row_shapes,
            &grid.row_bounds,
        );
        response
    }

    fn render_grid(&mut self, ui: &mut Ui) -> GridResult {
        /* WHY: 背景をセルより先に予約し、文字の背面へ描画する。 */
        let header_shape = Some(ui.painter().add(egui::Shape::Noop));
        let row_shapes = (0..self.table.rows.len())
            .filter(|index| index % 2 == 1)
            .map(|index| (index, ui.painter().add(egui::Shape::Noop)))
            .collect();
        let mut result = GridResult {
            header_shape,
            header_bounds: None,
            boundaries: Vec::new(),
            row_shapes,
            row_bounds: Vec::new(),
        };
        ui.spacing_mut().item_spacing.x = ITEM_SPACING;
        /* WHY: セルの余白で行間を確保するため、Grid の縦間隔を重ねない。 */
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut grid = egui::Grid::new(self.table_id.with("grid"))
            .num_columns(self.layout.columns)
            .striped(false)
            .min_col_width(MIN_COL_WIDTH);
        if TableLayoutCalculator::has_uniform_widths(&self.layout.column_widths) {
            grid = grid
                .min_col_width(self.layout.column_widths[0])
                .max_col_width(self.layout.column_widths[0]);
        }
        grid.show(ui, |ui| self.render_cells(ui, &mut result));
        result
    }

    fn render_cells(&mut self, ui: &mut Ui, result: &mut GridResult) {
        let mut header_bottom = None;
        KatanaTableRendererParts::render_header(
            ui,
            self.cache,
            &self.table,
            self.alignments,
            &mut result.boundaries,
            &self.layout.column_widths,
            self.render_cell,
            self.layout.columns,
            &mut result.header_bounds,
            &mut header_bottom,
        );
        KatanaTableRendererParts::render_body(
            ui,
            self.cache,
            &self.table,
            self.alignments,
            &self.layout.column_widths,
            self.render_cell,
            self.layout.columns,
            &mut result.row_bounds,
            header_bottom,
        );
    }
}
