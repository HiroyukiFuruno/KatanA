use super::video::maybe_capture_recording_frame;
use super::*;

impl Execution<'_> {
    pub(super) fn app_action(&mut self, other: &UiAction) -> Result<bool> {
        let app_action = match other {
            UiAction::ToggleToc => AppAction::ToggleToc,
            UiAction::ToggleSplitView => {
                AppAction::SetViewMode(katana_ui::app_state::ViewMode::Split)
            }
            UiAction::ToggleSettings => AppAction::ToggleSettings,
            UiAction::ToggleExplorer => AppAction::ToggleExplorer,
            UiAction::ToggleSlideshow => AppAction::ToggleSlideshow,
            UiAction::ToggleStoryPanel => AppAction::ToggleStoryPanel,
            UiAction::ToggleExportPanel => AppAction::ToggleExportPanel,
            UiAction::OpenChangelog => AppAction::ShowReleaseNotes,
            UiAction::OpenHelpDemo => AppAction::OpenHelpDemo,
            UiAction::SelectNextTab => AppAction::SelectNextTab,
            UiAction::RefreshDocument => AppAction::RefreshDocument { is_manual: true },
            UiAction::ConfirmCurrentDiffReviewFile => AppAction::ConfirmCurrentDiffReviewFile,
            UiAction::OpenSettingsTab { .. }
            | UiAction::OpenUrl { .. }
            | UiAction::OpenFixtureUrl { .. }
            | UiAction::OpenFixtureDocumentUrl { .. }
            | UiAction::OpenFixtureDocumentErrorUrl { .. }
            | UiAction::ForceOpenAccordion { .. }
            | UiAction::OpenIconsAdvancedPanel
            | UiAction::ScrollDown { .. }
            | UiAction::SetScrollOffset { .. }
            | UiAction::OpenFirstChangelogSection
            | UiAction::SetViewMode { .. }
            | UiAction::RunCommandPalette { .. }
            | UiAction::RunGlobalSearch { .. }
            | UiAction::RunDocumentSearch { .. }
            | UiAction::SelectThemePresetInSettings { .. }
            | UiAction::SlideshowNavigate { .. }
            | UiAction::SelectDemoTab { .. }
            | UiAction::OpenProblemsPanel
            | UiAction::CloseSearchModal
            | UiAction::CloseDocSearch
            | UiAction::CloseActiveDocument { .. }
            | UiAction::CloseAllDocuments { .. }
            | UiAction::RunMixedDocumentCycles { .. }
            | UiAction::RefreshDiagnostics
            | UiAction::DocumentNext { .. }
            | UiAction::ApplyLintFixesForActiveFile
            | UiAction::ClickNode { .. }
            | UiAction::HoverAt { .. }
            | UiAction::ClickAt { .. }
            | UiAction::ClickHtmlViewportFraction { .. }
            | UiAction::PressKey { .. }
            | UiAction::BurstHtmlInput { .. }
            | UiAction::ClickRgbRegion { .. }
            | UiAction::TypeText { .. }
            | UiAction::ResizeWindow { .. }
            | UiAction::DragByLabel { .. } => unreachable!(),
        };
        self.harness.state_mut().trigger_action(app_action);
        let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
        for _ in 0..fps {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
        }
        Ok(true)
    }
}
