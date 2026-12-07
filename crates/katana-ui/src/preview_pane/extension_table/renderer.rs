use egui::Ui;
use egui_commonmark::{CommonMarkCache, CommonMarkOptions, EventIteratorItem, Table};
use pulldown_cmark::Alignment;

use super::render_session::TableRenderSession;

pub struct KatanaTableRenderer;

#[cfg(test)]
#[path = "renderer_tests.rs"]
mod renderer_tests;

impl KatanaTableRenderer {
    pub fn render<'e>(
        ui: &mut Ui,
        cache: &mut CommonMarkCache,
        _render_cell_options: &CommonMarkOptions,
        table_data: Table<'e>,
        alignments: &[Alignment],
        max_width: f32,
        render_cell: &mut dyn FnMut(&mut Ui, &mut CommonMarkCache, &[EventIteratorItem<'e>]),
    ) -> egui::Response {
        /* WHY: 表ごとに異なる ID を使い、レイアウトとスクロール状態の混同を防ぐ。 */
        let table_id = ui.next_auto_id().with("table");
        TableRenderSession::new(
            ui,
            cache,
            table_data,
            alignments,
            max_width,
            render_cell,
            table_id,
        )
        .render(ui)
    }
}
