use super::browser_frames::click_at_and_wait_for_html_frame;
use super::browser_frames::html_viewport_fraction_position;
use super::frame_progress::step_for_seconds;
use super::input::click_at;
use super::navigation::assert_node_bounds;
use super::navigation::click_node;
use super::*;

impl Execution<'_> {
    pub(super) fn pointer_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::ClickNode {
                label,
                button,
                wait_seconds,
                expected_bounds,
            } => {
                if let Some(bounds) = expected_bounds {
                    let rect = self.harness.get_by_label(label).rect();
                    assert_node_bounds(rect, self.harness.ctx.viewport_rect(), *bounds)?;
                }
                click_node(&mut self.harness, label, *button);
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
            }
            UiAction::HoverAt { x, y, wait_seconds } => {
                self.harness.hover_at(egui::pos2(*x, *y));
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
            }
            UiAction::ClickAt {
                x,
                y,
                button,
                wait_seconds,
                wait_for_html_frame,
            } => {
                if *wait_for_html_frame {
                    click_at_and_wait_for_html_frame(
                        &mut self.harness,
                        self.recording.as_mut(),
                        egui::pos2(*x, *y),
                        *button,
                        *wait_seconds,
                    )?;
                } else {
                    click_at(&mut self.harness, egui::pos2(*x, *y), *button);
                    step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
                }
            }
            UiAction::ClickHtmlViewportFraction {
                x_fraction,
                y_fraction,
                button,
                wait_seconds,
                wait_for_html_frame,
            } => {
                let position =
                    html_viewport_fraction_position(&mut self.harness, *x_fraction, *y_fraction)?;
                if *wait_for_html_frame {
                    click_at_and_wait_for_html_frame(
                        &mut self.harness,
                        self.recording.as_mut(),
                        position,
                        *button,
                        *wait_seconds,
                    )?;
                } else {
                    click_at(&mut self.harness, position, *button);
                    step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
                }
            }
            _ => bail!("invalid action for pointer_actions"),
        }
        Ok(true)
    }
}
