use super::frame_progress::step_for_seconds;
use super::input::click_at;
use super::viewport::physical_png_bounds;
use super::*;

impl Execution<'_> {
    pub(super) fn color_target(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::ClickRgbRegion {
                rgb,
                tolerance,
                min_region_pixels,
                search_bounds,
                button,
                wait_seconds,
            } => {
                let image = self
                    .harness
                    .render()
                    .map_err(|error| anyhow::anyhow!("render failed before RGB click: {error}"))?;
                let effective_search_bounds = (*search_bounds).or_else(|| {
                    self.harness
                        .state_mut()
                        .html_browser_display_rect_for_test()
                        .and_then(|rect| {
                            physical_png_bounds(
                                rect,
                                image.width(),
                                image.height(),
                                HARNESS_PIXELS_PER_POINT,
                            )
                        })
                });
                let region = crate::capture::locate_largest_color_region_in_image(
                    &image,
                    *rgb,
                    *tolerance,
                    *min_region_pixels,
                    effective_search_bounds,
                )
                .map_err(|error| {
                    let diagnostic = self.output_dir.join(format!(
                        "rgb-click-failure-step-{:02}.png",
                        self.step_index + 1
                    ));
                    if let Err(save_error) = image.save(&diagnostic) {
                        return anyhow::anyhow!(
                            "{error}; additionally failed to save {}: {save_error}",
                            diagnostic.display()
                        );
                    }
                    anyhow::anyhow!("{error}; rendered frame saved to {}", diagnostic.display())
                })?;
                let point = egui::pos2(
                    region.center_x as f32 / HARNESS_PIXELS_PER_POINT,
                    region.center_y as f32 / HARNESS_PIXELS_PER_POINT,
                );
                let browser_geometry = self
                    .harness
                    .state_mut()
                    .html_browser_display_rect_for_test()
                    .zip(
                        self.harness
                            .state_mut()
                            .html_browser_frame_viewport_for_test(),
                    )
                    .zip(
                        self.harness
                            .state_mut()
                            .html_browser_frame_scroll_metrics_for_test(),
                    );
                println!(
                    "  click RGB({},{},{}): region {}..={}, {}..={} ({} pixels); harness point ({:.1}, {:.1}); browser geometry {browser_geometry:?}",
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    region.min_x,
                    region.max_x,
                    region.min_y,
                    region.max_y,
                    region.pixels,
                    point.x,
                    point.y,
                );
                click_at(&mut self.harness, point, *button);
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
            }
            _ => bail!("invalid action for color_target"),
        }
        Ok(true)
    }
}
