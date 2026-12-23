use super::frame_progress::step_for_seconds;
use super::input::dispatch_html_input_burst_and_wait;
use super::input::press_key;
use super::input::press_key_and_wait_for_html_frames;
use super::input::screenshot_key;
use super::*;

impl Execution<'_> {
    pub(super) fn browser_input(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::PressKey {
                key,
                wait_seconds,
                wait_for_html_frame,
            } => {
                let key = screenshot_key(key)?;
                if *wait_for_html_frame {
                    press_key_and_wait_for_html_frames(
                        &mut self.harness,
                        self.recording.as_mut(),
                        key,
                        *wait_seconds,
                    )?;
                } else {
                    press_key(&mut self.harness, key);
                    step_for_seconds(&mut self.harness, self.recording.as_mut(), *wait_seconds)?;
                }
            }
            UiAction::BurstHtmlInput {
                count,
                timeout_seconds,
            } => {
                dispatch_html_input_burst_and_wait(
                    &mut self.harness,
                    self.recording.as_mut(),
                    *count,
                    *timeout_seconds,
                )?;
            }
            _ => bail!("invalid action for browser_input"),
        }
        Ok(true)
    }
}
