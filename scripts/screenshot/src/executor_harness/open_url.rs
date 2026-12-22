use super::browser_open::open_url_and_wait_for_html_frame;
use super::document_frames::assert_document_frame;
use super::document_frames::wait_for_document_failure;
use super::document_frames::wait_for_document_frame;
use super::frame_progress::document_frame_identity;
use super::frame_progress::step_for_seconds;
use super::*;

impl Execution<'_> {
    pub(super) fn open_url(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenUrl {
                url,
                timeout_seconds,
                expected_error_contains,
            } => {
                open_url_and_wait_for_html_frame(
                    &mut self.harness,
                    self.recording.as_mut(),
                    url,
                    *timeout_seconds,
                    expected_error_contains.as_deref(),
                )?;
            }
            UiAction::OpenFixtureUrl {
                path,
                wait_seconds,
                expected_error_contains,
            } => {
                let server = self
                    .http_server
                    .as_ref()
                    .context("open_fixture_url requires fixture.http_server")?;
                let url = server.url(path)?;
                if let Some(expected) = expected_error_contains {
                    open_url_and_wait_for_html_frame(
                        &mut self.harness,
                        self.recording.as_mut(),
                        &url,
                        *wait_seconds,
                        Some(expected),
                    )?;
                    return Ok(false);
                }
                println!(
                    "  queue fixture URL {url}; pending before queue: {:?}",
                    self.harness.state_mut().pending_action_for_test()
                );
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::OpenUrl(url));
                self.harness.ctx.request_repaint();
                step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
                let app = self.harness.state_mut();
                println!(
                    "  URL action state: pending={:?}, loading={}, input={:?}, error={:?}",
                    app.pending_action_for_test(),
                    app.app_state_for_test().url_tab.is_loading,
                    app.app_state_for_test().url_tab.input,
                    app.app_state_for_test().url_tab.last_error,
                );
            }
            UiAction::OpenFixtureDocumentUrl {
                path,
                timeout_seconds,
                expected_document_format,
                expected_document_item_count,
                expected_document_node_kind,
            } => {
                let server = self
                    .http_server
                    .as_ref()
                    .context("open_fixture_document_url requires fixture.http_server")?;
                let url = server.url(path)?;
                let previous = document_frame_identity(&mut self.harness);
                let previous_failure = self.harness.state_mut().document_failure_for_test();
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::OpenUrl(url));
                self.harness.ctx.request_repaint();
                let (_, frame) = wait_for_document_frame(
                    &mut self.harness,
                    self.recording.as_mut(),
                    previous,
                    previous_failure,
                    *timeout_seconds,
                )?;
                assert_document_frame(
                    Some(expected_document_format),
                    Some(*expected_document_item_count),
                    Some(expected_document_node_kind),
                    &frame,
                )?;
            }
            UiAction::OpenFixtureDocumentErrorUrl {
                path,
                timeout_seconds,
                expected_error_contains,
            } => {
                let server = self
                    .http_server
                    .as_ref()
                    .context("open_fixture_document_error_url requires fixture.http_server")?;
                let url = server.url(path)?;
                let previous_failure = self.harness.state_mut().document_failure_for_test();
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::OpenUrl(url));
                self.harness.ctx.request_repaint();
                wait_for_document_failure(
                    &mut self.harness,
                    self.recording.as_mut(),
                    previous_failure.as_deref(),
                    expected_error_contains,
                    *timeout_seconds,
                )?;
            }
            _ => bail!("invalid action for open_url"),
        }
        Ok(true)
    }
}
