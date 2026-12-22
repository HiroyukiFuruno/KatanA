use super::browser_assertions::async_assert_deadline;
use super::document_frames::assert_document_frame;
use super::frame_progress::document_frame_identity;
use super::video::maybe_capture_recording_frame;
use super::viewport::assert_active_document;
use super::workspace::sleep_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn open_workspace(&mut self, s: &crate::request::OpenWorkspaceStep) -> Result<()> {
        let path = PathBuf::from(&s.path)
            .canonicalize()
            .with_context(|| format!("workspace path not found: {}", s.path))?;
        self.harness
            .state_mut()
            .trigger_action(AppAction::OpenWorkspace(path));
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(60.0);
        let frames = ((s.wait_seconds * fps) as usize).max(30);
        for _ in 0..frames {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
        }
        for _ in 0..200 {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            if !self
                .harness
                .state_mut()
                .app_state_mut()
                .workspace
                .is_loading
            {
                break;
            }
        }

        Ok(())
    }
    pub(super) fn assert_active_document(
        &mut self,
        s: &crate::request::AssertActiveDocumentStep,
    ) -> Result<()> {
        assert_active_document(&mut self.harness, s)?;

        Ok(())
    }
    pub(super) fn assert_document_frame(
        &mut self,
        s: &crate::request::AssertDocumentFrameStep,
    ) -> Result<()> {
        let deadline = async_assert_deadline(s.timeout_seconds)?;
        loop {
            let frame = document_frame_identity(&mut self.harness);
            if frame
                .as_ref()
                .is_some_and(|frame| frame.active_index == s.active_index)
            {
                break;
            }
            ensure!(
                Instant::now() < deadline,
                "document frame did not reach active index {}: {:?}",
                s.active_index,
                frame
            );
            ensure!(
                self.harness
                    .state_mut()
                    .document_failure_for_test()
                    .is_none(),
                "document failed while waiting for selected sheet"
            );
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(60.0);
        }
        let frame = document_frame_identity(&mut self.harness)
            .context("expected an active document frame")?;
        assert_document_frame(
            Some(&s.format),
            Some(s.item_count),
            Some(&s.node_kind),
            &frame,
        )?;
        ensure!(
            frame.active_index == s.active_index,
            "document active index mismatch: expected {}, got {}",
            s.active_index,
            frame.active_index
        );

        Ok(())
    }
}
