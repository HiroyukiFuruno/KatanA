use super::command_palette::run_command_palette;
use super::navigation::navigate_slideshow;
use super::navigation::select_theme_preset_in_settings;
use super::search::run_document_search;
use super::search::run_global_search;
use super::video::maybe_capture_recording_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn search_actions(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::SetViewMode { mode } => {
                use katana_ui::app_state::ViewMode;
                let view_mode = match mode.as_str() {
                    "preview_only" => ViewMode::PreviewOnly,
                    "code_only" => ViewMode::CodeOnly,
                    "split" => ViewMode::Split,
                    other => {
                        println!(
                            "  WARNING: unknown view mode {other:?}, defaulting to preview_only"
                        );
                        ViewMode::PreviewOnly
                    }
                };
                self.harness
                    .state_mut()
                    .trigger_action(AppAction::SetViewMode(view_mode));
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            UiAction::RunCommandPalette {
                query,
                katana_mode,
                execute_first,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => {
                run_command_palette(
                    &mut self.harness,
                    self.recording.as_mut(),
                    query,
                    *katana_mode,
                    *execute_first,
                    keystroke_delay_seconds.unwrap_or(0.08),
                    pause_after_seconds.unwrap_or(0.45),
                )?;
            }
            UiAction::RunGlobalSearch {
                query,
                tab,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => {
                run_global_search(
                    &mut self.harness,
                    self.recording.as_mut(),
                    query,
                    tab,
                    keystroke_delay_seconds.unwrap_or(0.06),
                    pause_after_seconds.unwrap_or(0.6),
                )?;
            }
            UiAction::RunDocumentSearch {
                query,
                next_count,
                keystroke_delay_seconds,
                pause_after_seconds,
            } => {
                run_document_search(
                    &mut self.harness,
                    self.recording.as_mut(),
                    query,
                    next_count.unwrap_or(0),
                    keystroke_delay_seconds.unwrap_or(0.06),
                    pause_after_seconds.unwrap_or(0.5),
                )?;
            }
            UiAction::SelectThemePresetInSettings { preset } => {
                select_theme_preset_in_settings(
                    &mut self.harness,
                    self.recording.as_mut(),
                    preset,
                )?;
            }
            UiAction::SlideshowNavigate {
                direction,
                steps,
                wait_seconds,
            } => {
                navigate_slideshow(
                    &mut self.harness,
                    self.recording.as_mut(),
                    direction,
                    *steps,
                    *wait_seconds,
                )?;
            }
            _ => bail!("invalid action for search_actions"),
        }
        Ok(true)
    }
}
