const FOLLOWING_TEXT: &str = "Support helps cover:";
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use eframe::egui;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::HtmlLogicOps;
const HTML_BADGE_HEIGHT_MIN: f32 = 28.0;

const HTML: &str = concat!(
    "<p align=\"center\">",
    "<a href=\"https://github.com/sponsors/HiroyukiFuruno\">",
    "<img src=\"data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxNDQiIGhlaWdodD0iMjgiPjxyZWN0IHdpZHRoPSIxNDQiIGhlaWdodD0iMjgiIGZpbGw9IiNlYTRhYWEiLz48L3N2Zz4=\" alt=\"Sponsor\">",
    "</a>",
    "</p>",
);
#[test]
fn html_block_badge_advances_cursor_before_following_text() {
    let after_html_y = Rc::new(Cell::new(0.0_f32));
    let after_html_y_capture = Rc::clone(&after_html_y);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 240.0))
        .build_ui(move |ui| {
            crate::svg_loader::KatanaSvgLoader::install(ui.ctx());
            ui.vertical(|ui| {
                HtmlLogicOps::render_html_block(ui, HTML, None, Path::new("/tmp/README.md"));
                after_html_y_capture.set(ui.next_widget_position().y);
                ui.label(FOLLOWING_TEXT);
            });
        });
    harness.step();
    harness.run();

    let label = harness.get_by_label(FOLLOWING_TEXT);
    let bounds = label
        .accesskit_node()
        .raw_bounds()
        .expect("following label should have bounds");
    let gap_from_top = bounds.y0 as f32;
    assert_badge_height(&after_html_y, gap_from_top);
}
fn assert_badge_height(after_html_y: &Cell<f32>, gap_from_top: f32) {
    assert!(
        after_html_y.get() >= HTML_BADGE_HEIGHT_MIN,
        "HTML badge block must advance cursor by a meaningful height, got {:.1}",
        after_html_y.get()
    );
    assert!(
        gap_from_top >= HTML_BADGE_HEIGHT_MIN,
        "Following text must render below the badge row, got Y={gap_from_top:.1}"
    );
}
