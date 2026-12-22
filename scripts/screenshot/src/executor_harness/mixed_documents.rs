use super::browser_open::wait_for_html_browser_frame;
use super::document_frames::assert_document_frame;
use super::document_frames::wait_for_document_frame;
use super::frame_progress::document_frame_identity;
use super::frame_progress::html_browser_frame_identity;
use super::lifecycle::close_active_document_and_wait_for_idle;
use super::workspace::find_workspace_file;
use super::*;

impl Execution<'_> {
    pub(super) fn mixed_documents(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::RunMixedDocumentCycles {
                html_file_name,
                document_file_name,
                cycles,
                html_timeout_seconds,
                document_timeout_seconds,
                close_timeout_seconds,
                expected_document_format,
                expected_document_item_count,
                expected_document_node_kind,
            } => {
                ensure!(*cycles > 0, "mixed document cycle count must be positive");
                let (html_path, document_path) = {
                    let state = self.harness.state_mut().app_state_mut();
                    let workspace = state
                        .workspace
                        .data
                        .as_ref()
                        .context("mixed document cycles require an open workspace")?;
                    let html_path = find_workspace_file(
                        &workspace.tree,
                        self.workspace_dir_for_lookup.as_deref(),
                        html_file_name,
                    )
                    .with_context(|| format!("HTML cycle file {html_file_name:?} was not found"))?;
                    let document_path = find_workspace_file(
                        &workspace.tree,
                        self.workspace_dir_for_lookup.as_deref(),
                        document_file_name,
                    )
                    .with_context(|| {
                        format!("document cycle file {document_file_name:?} was not found")
                    })?;
                    (html_path, document_path)
                };
                for cycle in 1..=*cycles {
                    let previous_html = html_browser_frame_identity(&mut self.harness);
                    self.harness
                        .state_mut()
                        .trigger_action(AppAction::SelectDocument(html_path.clone()));
                    wait_for_html_browser_frame(
                        &mut self.harness,
                        self.recording.as_mut(),
                        previous_html,
                        *html_timeout_seconds,
                    )?;
                    self.observed_frames.html = self.observed_frames.html.saturating_add(1);
                    close_active_document_and_wait_for_idle(
                        &mut self.harness,
                        self.recording.as_mut(),
                        *close_timeout_seconds,
                        &format!("mixed cycle {cycle} HTML close"),
                    )?;

                    let previous_document = document_frame_identity(&mut self.harness);
                    let previous_failure = self.harness.state_mut().document_failure_for_test();
                    self.harness
                        .state_mut()
                        .trigger_action(AppAction::SelectDocument(document_path.clone()));
                    let (_, frame) = wait_for_document_frame(
                        &mut self.harness,
                        self.recording.as_mut(),
                        previous_document,
                        previous_failure,
                        *document_timeout_seconds,
                    )?;
                    assert_document_frame(
                        Some(expected_document_format),
                        Some(*expected_document_item_count),
                        Some(expected_document_node_kind),
                        &frame,
                    )?;
                    self.observed_frames.document = self.observed_frames.document.saturating_add(1);
                    close_active_document_and_wait_for_idle(
                        &mut self.harness,
                        self.recording.as_mut(),
                        *close_timeout_seconds,
                        &format!("mixed cycle {cycle} document close"),
                    )?;
                    println!("  mixed document cycle {cycle}/{cycles} completed");
                }
            }
            _ => bail!("invalid action for mixed_documents"),
        }
        Ok(true)
    }
}
