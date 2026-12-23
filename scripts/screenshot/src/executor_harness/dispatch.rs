use super::*;

impl Execution<'_> {
    pub(super) fn execute(&mut self, step: &Step) -> Result<bool> {
        match step {
            Step::Launch(s) => self.launch(s)?,
            Step::Wait(s) => self.wait(s)?,
            Step::Screenshot(s) => self.screenshot(s)?,
            Step::AssertScreenshotChanged(assertion) => {
                self.assert_screenshot_changed(assertion)?
            }
            Step::AssertScreenshotContainsRgb(assertion) => {
                self.assert_screenshot_contains_rgb(assertion)?
            }
            Step::RecordStart(s) => self.record_start(s)?,
            Step::RecordStop(_) => self.record_stop()?,
            Step::Scroll(s) => self.scroll(s)?,
            Step::ExportPng(s) => self.export_png(s)?,
            Step::OpenFile(s) => self.open_file(s)?,
            Step::OpenWorkspace(s) => self.open_workspace(s)?,
            Step::AssertActiveDocument(s) => self.assert_active_document(s)?,
            Step::AssertDocumentFrame(s) => self.assert_document_frame(s)?,
            Step::AssertHtmlBrowserOrigin(s) => self.assert_html_browser_origin(s)?,
            Step::AssertHtmlBrowserFrameContainsRgb(s) => {
                self.assert_html_browser_frame_contains_rgb(s)?
            }
            Step::AssertHtmlBrowserViewportMatchesDisplayRect => {
                self.assert_html_browser_viewport_matches_display_rect()?
            }
            Step::AssertHtmlBrowserDisplayCornersRgb(s) => {
                self.assert_html_browser_display_corners_rgb(s)?
            }
            Step::AssertHttpRequests(s) => self.assert_http_requests(s)?,
            Step::AssertUrlHistory(s) => self.assert_url_history(s)?,
            Step::AssertDiffReview(s) => self.assert_diff_review(s)?,
            Step::RecordRuntimeSnapshot(s) => self.record_runtime_snapshot(s)?,
            Step::RecordPreviewGeometry(s) => self.record_preview_geometry(s)?,
            Step::RecordTypography(s) => self.record_typography(s)?,
            Step::AssertRuntimeSnapshot(s) => self.assert_runtime_snapshot(s)?,
            Step::Drag(step) => self.drag(step)?,
            Step::Quit => {}
            Step::Action(a) => return self.apply_action(&a.action),
        }
        Ok(true)
    }
    pub(super) fn apply_action(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenUrl { .. }
            | UiAction::OpenFixtureUrl { .. }
            | UiAction::OpenFixtureDocumentUrl { .. }
            | UiAction::OpenFixtureDocumentErrorUrl { .. } => self.open_url(action),
            UiAction::OpenSettingsTab { .. }
            | UiAction::ForceOpenAccordion { .. }
            | UiAction::OpenIconsAdvancedPanel
            | UiAction::ScrollDown { .. }
            | UiAction::SetScrollOffset { .. }
            | UiAction::OpenFirstChangelogSection => self.settings(action),
            UiAction::SetViewMode { .. }
            | UiAction::RunCommandPalette { .. }
            | UiAction::RunGlobalSearch { .. }
            | UiAction::RunDocumentSearch { .. }
            | UiAction::SelectThemePresetInSettings { .. }
            | UiAction::SlideshowNavigate { .. } => self.search_actions(action),
            UiAction::SelectDemoTab { .. }
            | UiAction::OpenProblemsPanel
            | UiAction::CloseSearchModal
            | UiAction::CloseDocSearch
            | UiAction::CloseActiveDocument { .. }
            | UiAction::CloseAllDocuments { .. } => self.tab_actions(action),
            UiAction::RunMixedDocumentCycles { .. } => self.mixed_documents(action),
            UiAction::RefreshDiagnostics
            | UiAction::DocumentNext { .. }
            | UiAction::ApplyLintFixesForActiveFile => self.document_actions(action),
            UiAction::ClickNode { .. }
            | UiAction::HoverAt { .. }
            | UiAction::ClickAt { .. }
            | UiAction::ClickHtmlViewportFraction { .. } => self.pointer_actions(action),
            UiAction::PressKey { .. } | UiAction::BurstHtmlInput { .. } => {
                self.browser_input(action)
            }
            UiAction::ClickRgbRegion { .. } => self.color_target(action),
            UiAction::TypeText { .. }
            | UiAction::ResizeWindow { .. }
            | UiAction::DragByLabel { .. } => self.window_input(action),
            other => self.app_action(other),
        }
    }
}
