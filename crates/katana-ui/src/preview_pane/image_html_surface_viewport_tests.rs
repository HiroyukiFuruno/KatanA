use super::geometry::browser_viewport_for_ui;
use super::*;
use eframe::egui::Vec2;
const DEVICE_SCALE_FACTOR: f32 = 2.0;
const UI_WIDTH: f32 = 100.0;
const UI_HEIGHT: f32 = 50.0;
const FRAME_WIDTH: u32 = 200;
const FRAME_HEIGHT: u32 = 100;
const MAX_TEXTURE_SIDE: usize = 2048;

#[test]
fn browser_viewport_uses_physical_pixels_for_high_density_ui() {
    let viewport = browser_viewport_for_ui(
        Vec2::new(UI_WIDTH, UI_HEIGHT),
        DEVICE_SCALE_FACTOR,
        MAX_TEXTURE_SIDE,
    );

    assert_eq!(
        viewport,
        HtmlBrowserViewport::new(FRAME_WIDTH, FRAME_HEIGHT, DEVICE_SCALE_FACTOR).ok()
    );
}

#[test]
fn browser_viewport_preserves_logical_size_within_texture_limits() -> Result<(), String> {
    let logical = Vec2::new(1079.0, 642.5);
    let viewport = browser_viewport_for_ui(logical, DEVICE_SCALE_FACTOR, MAX_TEXTURE_SIDE)
        .ok_or_else(|| "limited browser viewport was not created".to_string())?;

    assert!(viewport.width <= MAX_TEXTURE_SIDE as u32);
    assert!(viewport.height <= MAX_TEXTURE_SIDE as u32);
    assert!((viewport.logical_width() - logical.x).abs() <= 0.5);
    assert!((viewport.logical_height() - logical.y).abs() <= 0.5);
    Ok(())
}

#[test]
fn frame_display_size_returns_logical_ui_size() -> Result<(), String> {
    let viewport = HtmlBrowserViewport::new(FRAME_WIDTH, FRAME_HEIGHT, DEVICE_SCALE_FACTOR)
        .map_err(|error| error.to_string())?;

    assert_eq!(frame_display_size(viewport), Vec2::new(UI_WIDTH, UI_HEIGHT));
    Ok(())
}

#[test]
fn frame_coordinates_follow_the_displayed_frame_scale() -> Result<(), String> {
    let viewport = HtmlBrowserViewport::new(FRAME_WIDTH, FRAME_HEIGHT, DEVICE_SCALE_FACTOR)
        .map_err(|error| error.to_string())?;
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), Vec2::new(UI_WIDTH, UI_HEIGHT));

    assert_eq!(
        frame_position(rect, egui::pos2(60.0, 45.0), viewport),
        egui::pos2(100.0, 50.0)
    );
    assert_eq!(
        frame_scroll_delta(rect, Vec2::new(5.0, 2.5), viewport),
        Vec2::new(10.0, 5.0)
    );
    Ok(())
}
