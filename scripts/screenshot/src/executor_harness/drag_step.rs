use super::drag::perform_drag_by_labels;
use super::*;

impl Execution<'_> {
    pub(super) fn drag(&mut self, step: &crate::request::DragStep) -> Result<()> {
        perform_drag_by_labels(
            &mut self.harness,
            self.recording.as_mut(),
            &step.from_label,
            &step.to_label,
            step.move_steps(),
            step.hold_seconds.unwrap_or(0.0),
            step.wait_seconds,
        )?;

        Ok(())
    }
}
