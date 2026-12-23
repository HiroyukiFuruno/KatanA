use super::video::maybe_capture_recording_frame;
use super::workspace::first_file_in_tree;
use super::workspace::sleep_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn launch(&mut self, s: &crate::request::LaunchStep) -> Result<()> {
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
        // Auto-select the first file so editor is populated
        let first = self
            .auto_select_first_file
            .then(|| {
                self.harness
                    .state_mut()
                    .app_state_mut()
                    .workspace
                    .data
                    .as_ref()
                    .and_then(|ws| first_file_in_tree(&ws.tree))
            })
            .flatten();
        if let Some(path) = first {
            self.harness
                .state_mut()
                .trigger_action(AppAction::SelectDocument(path));
            let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
            for _ in 0..fps {
                self.harness.step();
                maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            }
        }

        Ok(())
    }
    pub(super) fn wait(&mut self, s: &crate::request::WaitStep) -> Result<()> {
        // Step egui frames AND sleep real time so async work (network
        // fetches, subprocess launches) actually completes.
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(60.0);
        let frames = ((s.seconds * fps) as usize).max(1);
        for _ in 0..frames {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }

        Ok(())
    }
}
