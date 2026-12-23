use super::browser_assertions::wait_for_browser_scroll;
use super::video::maybe_capture_recording_frame;
use super::viewport::scroll_delta;
use super::workspace::sleep_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn scroll(&mut self, s: &crate::request::ScrollStep) -> Result<()> {
        let scroll_expectation = self
            .harness
            .state_mut()
            .html_browser_frame_scroll_metrics_for_test()
            .and_then(|(scroll_y, _)| {
                let viewport_height = self
                    .harness
                    .state_mut()
                    .html_browser_frame_viewport_for_test()?
                    .1;
                let display_height = self
                    .harness
                    .state_mut()
                    .html_browser_display_rect_for_test()?
                    .height();
                (display_height > 0.0).then_some((scroll_y, viewport_height / display_height))
            });
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(60.0);
        let frames = ((s.duration_seconds * fps) as usize).max(1);
        let delta_per_frame = s.pixels / frames as f32;
        let mut delivered_browser_pixels = 0.0;
        for _ in 0..frames {
            let viewport = self.harness.ctx.viewport_rect();
            let pos = egui::pos2(viewport.center().x, viewport.center().y);
            let delta = scroll_delta(s.direction, delta_per_frame);
            self.harness
                .input_mut()
                .events
                .push(egui::Event::PointerMoved(pos));
            self.harness
                .input_mut()
                .events
                .push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta,
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                });
            self.harness.step();
            if let Some((_, browser_scale)) = scroll_expectation {
                let smooth_y = self.harness.ctx.input(|input| input.smooth_scroll_delta.y);
                delivered_browser_pixels += (-smooth_y * browser_scale).abs();
            }
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }
        let viewport = self.harness.ctx.viewport_rect();
        let pos = egui::pos2(viewport.center().x, viewport.center().y);
        self.harness
            .input_mut()
            .events
            .push(egui::Event::PointerMoved(pos));
        self.harness
            .input_mut()
            .events
            .push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::Vec2::ZERO,
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::End,
                source: egui::MouseWheelSource::Unknown,
            });
        for _ in 0..6 {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }
        if matches!(s.direction, ScrollDirection::Up | ScrollDirection::Down) {
            if let Some((initial_scroll, _)) = scroll_expectation {
                wait_for_browser_scroll(
                    &mut self.harness,
                    self.recording.as_mut(),
                    initial_scroll,
                    s.direction,
                    delivered_browser_pixels,
                )?;
            }
        }

        Ok(())
    }
}
