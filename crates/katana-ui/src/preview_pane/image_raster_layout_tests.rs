use super::{ImageLogicOps, RasterizedInteraction};
use crate::preview_pane::ViewerState;
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use katana_core::markdown::svg_rasterize::RasterizedSvg;
use std::sync::{Arc, Mutex};

#[path = "image_raster_layout_helpers.rs"]
mod image_raster_layout_helpers;
use image_raster_layout_helpers::build_rasterized_ui;

const RASTER_IMAGE_WIDTH: u32 = 1;
const RASTER_IMAGE_HEIGHT: u32 = 1;
const RASTER_IMAGE_INDEX: usize = 0;
const RASTER_OPAQUE_RED: [u8; 4] = [255, 0, 0, 255];
const CONTROL_OFFSET: f32 = 8.0;
const CONTROL_TOLERANCE: f32 = 1.0;
const ZERO_AREA: f32 = 0.0;
const MAX_SCALE: f32 = 1.0;
const CONTROL_COUNT: usize = 8;

#[derive(Clone, Copy)]
struct LayoutBounds {
    image: egui::Rect,
    selection: egui::Rect,
    following_cursor_y: f32,
    following_widget: egui::Rect,
}

#[test]
fn rasterized_wide_short_image_controls_are_below_image_and_inside_selection() {
    assert_rasterized_layout(egui::vec2(800.0, 480.0), egui::vec2(640.0, 24.0), true);
}

#[test]
fn rasterized_narrow_image_controls_are_below_image_and_inside_selection() {
    assert_rasterized_layout(egui::vec2(800.0, 480.0), egui::vec2(60.0, 160.0), true);
}

#[test]
fn rasterized_controls_stay_below_image_in_narrow_viewport() {
    assert_rasterized_layout(egui::vec2(160.0, 480.0), egui::vec2(640.0, 24.0), true);
}

#[test]
fn rasterized_hidden_controls_do_not_reserve_control_space() {
    assert_rasterized_layout(egui::vec2(800.0, 480.0), egui::vec2(640.0, 24.0), false);
}

fn assert_rasterized_layout(viewport: egui::Vec2, display_size: egui::Vec2, show_controls: bool) {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let (harness, recorded) = build_rasterized_harness(viewport, display_size, show_controls);
    let bounds = recorded
        .lock()
        .expect("layout bounds lock")
        .expect("rasterized caller rendered");
    assert_basic_raster_layout(bounds);
    if !show_controls {
        assert_hidden_controls(&harness, bounds, display_size);
        return;
    }
    assert_visible_controls(&harness, bounds, display_size);
}

fn build_rasterized_harness(
    viewport: egui::Vec2,
    display_size: egui::Vec2,
    show_controls: bool,
) -> (Harness<'static>, Arc<Mutex<Option<LayoutBounds>>>) {
    let recorded = Arc::new(Mutex::new(None));
    let output = Arc::clone(&recorded);
    let image = RasterizedSvg::new(
        RASTER_IMAGE_WIDTH,
        RASTER_IMAGE_HEIGHT,
        display_size.x,
        display_size.y,
        RASTER_OPAQUE_RED.to_vec(),
    );
    let harness = build_rasterized_ui(viewport, image, show_controls, output);
    (harness, recorded)
}

fn record_raster_bounds(
    output: &Arc<Mutex<Option<LayoutBounds>>>,
    image_bounds: Option<egui::Rect>,
    selection: egui::Rect,
    following_cursor_y: f32,
    following_widget: egui::Rect,
) {
    *output.lock().expect("layout bounds lock") = Some(LayoutBounds {
        image: image_bounds.expect("raster image allocation"),
        selection,
        following_cursor_y,
        following_widget,
    });
}

fn assert_basic_raster_layout(bounds: LayoutBounds) {
    let following = bounds.following_widget;
    assert!(
        bounds.following_cursor_y >= bounds.selection.bottom(),
        "cursor y={} must follow selection {:?}",
        bounds.following_cursor_y,
        bounds.selection
    );
    assert!(
        following.top() >= bounds.selection.bottom(),
        "following content {following:?} must start after selection {:?}, image {:?}",
        bounds.selection,
        bounds.image
    );
}

fn assert_hidden_controls(harness: &Harness<'_>, bounds: LayoutBounds, display_size: egui::Vec2) {
    assert!(
        harness
            .query_by_role(egui::accesskit::Role::Button)
            .is_none()
    );
    assert_eq!(bounds.selection, bounds.image);
    assert_eq!(bounds.image.height(), display_size.y);
}

fn assert_visible_controls(harness: &Harness<'_>, bounds: LayoutBounds, display_size: egui::Vec2) {
    let messages = crate::i18n::I18nOps::get();
    let controls = &messages.preview.diagram_controller;
    let fullscreen = harness.get_by_label(&controls.fullscreen).rect();
    assert!(bounds.image.contains_rect(fullscreen));
    assert!(
        (bounds.image.right() - fullscreen.right() - CONTROL_OFFSET).abs() <= CONTROL_TOLERANCE
    );
    assert!((fullscreen.top() - bounds.image.top() - CONTROL_OFFSET).abs() <= CONTROL_TOLERANCE);
    let scaled_height = display_size.y * (bounds.image.width() / display_size.x).min(MAX_SCALE);
    assert_eq!(
        bounds.image.height(),
        scaled_height.max(crate::diagram_controller::DiagramControllerOps::minimum_image_height())
    );

    assert_visible_control_buttons(
        harness,
        bounds,
        [
            controls.pan_up.as_str(),
            controls.zoom_in.as_str(),
            controls.pan_left.as_str(),
            controls.reset.as_str(),
            controls.pan_right.as_str(),
            controls.trackpad_help.as_str(),
            controls.pan_down.as_str(),
            controls.zoom_out.as_str(),
        ],
        fullscreen,
    );
}

fn assert_visible_control_buttons(
    harness: &Harness<'_>,
    bounds: LayoutBounds,
    labels: [&str; CONTROL_COUNT],
    fullscreen: egui::Rect,
) {
    let mut control_bounds = egui::Rect::NOTHING;
    /* WHY: 実際の呼び出し元が作るボタンの領域を調べ、補助関数だけの検証で重なりを見逃さない。 */
    for label in labels {
        let button = harness.get_by_label(label).rect();
        assert!(
            button.top() >= bounds.image.bottom(),
            "control {label}: {button:?}, image {:?}",
            bounds.image
        );
        assert_eq!(bounds.image.intersect(button).area(), ZERO_AREA);
        assert!(bounds.selection.contains_rect(button));
        control_bounds = control_bounds.union(button);
    }
    assert!((control_bounds.right() - fullscreen.right()).abs() <= CONTROL_TOLERANCE);
    assert!(bounds.selection.bottom() > bounds.image.bottom());
}
