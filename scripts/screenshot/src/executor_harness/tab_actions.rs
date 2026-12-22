use super::frame_progress::step_for_seconds;
use super::lifecycle::close_active_document_and_wait_for_idle;
use super::lifecycle::close_all_documents_and_wait_for_idle;
use super::*;

impl Execution<'_> {
    pub(super) fn tab_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::SelectDemoTab { file_name } => {
                let path = PathBuf::from(format!("Katana://Demo/{file_name}"));
                let is_open = self
                    .harness
                    .state_mut()
                    .app_state_mut()
                    .document
                    .open_documents
                    .iter()
                    .any(|doc| doc.path == path);
                if !is_open {
                    bail!(
                        "demo tab {:?} is not open; call open_help_demo before select_demo_tab",
                        file_name
                    );
                }
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::SelectDocument(path));
                step_for_seconds(&mut self.harness, self.recording.as_mut(), 1.0)?;
            }
            UiAction::OpenProblemsPanel => {
                self.harness
                    .state_mut()
                    .app_state_mut()
                    .diagnostics
                    .is_panel_open = true;
                step_for_seconds(&mut self.harness, self.recording.as_mut(), 1.0)?;
            }
            UiAction::CloseSearchModal => {
                self.harness
                    .state_mut()
                    .app_state_mut()
                    .layout
                    .show_search_modal = false;
                step_for_seconds(&mut self.harness, self.recording.as_mut(), 0.5)?;
            }
            UiAction::CloseDocSearch => {
                self.harness
                    .state_mut()
                    .app_state_mut()
                    .search
                    .doc_search_open = false;
                step_for_seconds(&mut self.harness, self.recording.as_mut(), 0.5)?;
            }
            UiAction::CloseActiveDocument { wait_seconds } => {
                close_active_document_and_wait_for_idle(
                    &mut self.harness,
                    self.recording.as_mut(),
                    *wait_seconds,
                    "close_active_document",
                )?;
                self.memory_observer
                    .observe(self.step_index, "close_active_document")?;
            }
            UiAction::CloseAllDocuments { wait_seconds } => {
                close_all_documents_and_wait_for_idle(
                    &mut self.harness,
                    self.recording.as_mut(),
                    *wait_seconds,
                )?;
                self.memory_observer
                    .observe(self.step_index, "close_all_documents")?;
            }
            _ => bail!("invalid action for tab_actions"),
        }
        Ok(true)
    }
}
