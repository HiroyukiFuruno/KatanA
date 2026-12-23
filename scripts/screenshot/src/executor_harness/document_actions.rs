use super::document_navigation::advance_document_and_wait;
use super::editor::apply_lint_fixes_for_active_file;
use super::frame_progress::step_for_seconds;
use super::*;

impl Execution<'_> {
    pub(super) fn document_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::RefreshDiagnostics => {
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::RefreshDiagnostics);
                step_for_seconds(&mut self.harness, self.recording.as_mut(), 1.0)?;
            }
            UiAction::DocumentNext { timeout_seconds } => {
                advance_document_and_wait(
                    &mut self.harness,
                    self.recording.as_mut(),
                    *timeout_seconds,
                )?;
            }
            UiAction::ApplyLintFixesForActiveFile => {
                apply_lint_fixes_for_active_file(&mut self.harness, self.recording.as_mut())?;
            }
            _ => bail!("invalid action for document_actions"),
        }
        Ok(true)
    }
}
