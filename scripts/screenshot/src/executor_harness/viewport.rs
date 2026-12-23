use super::*;

pub(super) fn physical_png_bounds(
    rect: egui::Rect,
    image_width: u32,
    image_height: u32,
    pixels_per_point: f32,
) -> Option<PngBounds> {
    if !rect.is_finite() || !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
        return None;
    }
    let min_x = (rect.min.x * pixels_per_point)
        .floor()
        .clamp(0.0, image_width as f32) as u32;
    let min_y = (rect.min.y * pixels_per_point)
        .floor()
        .clamp(0.0, image_height as f32) as u32;
    let max_x = (rect.max.x * pixels_per_point)
        .ceil()
        .clamp(0.0, image_width as f32) as u32;
    let max_y = (rect.max.y * pixels_per_point)
        .ceil()
        .clamp(0.0, image_height as f32) as u32;
    (max_x > min_x && max_y > min_y).then_some(PngBounds {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    })
}

pub(super) fn scroll_delta(direction: ScrollDirection, amount: f32) -> egui::Vec2 {
    match direction {
        ScrollDirection::Up => egui::vec2(0.0, amount),
        ScrollDirection::Down => egui::vec2(0.0, -amount),
        ScrollDirection::Left => egui::vec2(amount, 0.0),
        ScrollDirection::Right => egui::vec2(-amount, 0.0),
    }
}

pub(super) fn assert_active_document(
    harness: &mut Harness<'_, KatanaApp>,
    assertion: &AssertActiveDocumentStep,
) -> Result<()> {
    harness.run_steps(120);
    let path = {
        let app_state = harness.state_mut().app_state_mut();
        let document = app_state
            .active_document()
            .context("expected an active document, but no document is active")?;
        document.path.to_string_lossy().to_string()
    };
    if !path.contains(&assertion.path_contains) {
        bail!(
            "active document assertion failed: expected path to contain {:?}, got {:?}",
            assertion.path_contains,
            path
        );
    }
    println!("  active document matched: {path}");
    Ok(())
}
