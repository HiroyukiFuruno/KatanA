use super::drag::perform_drag_by_labels;
use super::frame_progress::step_for_seconds;
use super::*;

impl Execution<'_> {
    pub(super) fn window_input(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::TypeText { text, wait_seconds } => {
                self.harness
                    .input_mut()
                    .events
                    .push(egui::Event::Text(text.clone()));
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
            }
            UiAction::ResizeWindow {
                width,
                height,
                wait_seconds,
            } => {
                anyhow::ensure!(
                    *width > 0 && *height > 0,
                    "screenshot viewport dimensions must be positive"
                );
                self.harness
                    .set_size(egui::vec2(*width as f32, *height as f32));
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
            }
            UiAction::DragByLabel {
                from_label,
                to_label,
                move_steps,
                hold_seconds,
                wait_seconds,
            } => {
                perform_drag_by_labels(
                    &mut self.harness,
                    self.recording.as_mut(),
                    from_label,
                    to_label,
                    move_steps.as_ref().copied().unwrap_or(20),
                    hold_seconds.unwrap_or(0.0),
                    *wait_seconds,
                )?;
            }
            _ => bail!("invalid action for window_input"),
        }
        Ok(true)
    }
}
