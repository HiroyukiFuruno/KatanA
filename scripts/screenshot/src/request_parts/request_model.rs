use serde::Deserialize;
use std::collections::HashMap;

use crate::capture::PngBounds;

#[derive(Debug, Deserialize)]
pub struct Request {
    pub schema_version: String,
    pub name: String,
    #[serde(default)]
    pub fixture: Fixture,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Fixture {
    #[serde(default)]
    pub workspace_files: Vec<WorkspaceFile>,
    pub workspace_dir: Option<String>,
    #[serde(default)]
    pub settings: FixtureSettings,
    pub http_server: Option<HttpServerFixture>,
}

#[derive(Debug, Deserialize)]
pub struct HttpServerFixture {
    pub mount_prefix: String,
    #[serde(default)]
    pub redirects: HashMap<String, String>,
    #[serde(default)]
    pub declared_lengths: HashMap<String, usize>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum WorkspaceFile {
    Text { name: String, content: String },
    Copy { name: String, source: String },
}

impl WorkspaceFile {
    pub fn name(&self) -> &str {
        match self {
            Self::Text { name, .. } | Self::Copy { name, .. } => name,
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct FixtureSettings {
    pub font_size: Option<f32>,
    pub theme: Option<String>,
    pub preset: Option<String>,
    pub locale: Option<String>,
    pub explorer_visible: Option<bool>,
    pub no_extension: Option<bool>,
    pub linter_enabled: Option<bool>,
    pub auto_refresh: Option<bool>,
    pub auto_refresh_interval_secs: Option<f64>,
    pub slideshow_show_diagram_controls: Option<bool>,
    pub preview_show_diagram_controls: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Launch(LaunchStep),
    Wait(WaitStep),
    Screenshot(ScreenshotStep),
    AssertScreenshotChanged(AssertScreenshotChangedStep),
    AssertScreenshotContainsRgb(AssertScreenshotContainsRgbStep),
    RecordStart(RecordStartStep),
    RecordStop(RecordStopStep),
    Scroll(ScrollStep),
    /// Export the active document as PNG using the app's export pipeline, then save to output_dir.
    ExportPng(ExportPngStep),
    /// Open a file by name from the workspace tree.
    OpenFile(OpenFileStep),
    /// Open an absolute workspace path.
    OpenWorkspace(OpenWorkspaceStep),
    /// Assert that the active document matches the expected screenshot state.
    AssertActiveDocument(AssertActiveDocumentStep),
    /// Assert the active viewer frame, including its current page or sheet index.
    AssertDocumentFrame(AssertDocumentFrameStep),
    /// Assert that the active KRR frame retains the expected complete origin.
    AssertHtmlBrowserOrigin(AssertHtmlBrowserOriginStep),
    /// Assert pixels directly in the active KRR RGBA frame.
    AssertHtmlBrowserFrameContainsRgb(AssertHtmlBrowserFrameContainsRgbStep),
    /// Assert that the KRR frame dimensions equal the native HTML display rect.
    AssertHtmlBrowserViewportMatchesDisplayRect,
    /// Assert that the composed HTML display corners contain the page-owned color.
    AssertHtmlBrowserDisplayCornersRgb(AssertHtmlBrowserDisplayCornersRgbStep),
    /// Assert principal-document and subresource requests received by the loopback fixture.
    AssertHttpRequests(AssertHttpRequestsStep),
    /// Assert URL-tab history entries by final document URL suffix.
    AssertUrlHistory(AssertUrlHistoryStep),
    /// Assert that the active diff review state matches the expected content.
    AssertDiffReview(AssertDiffReviewStep),
    /// Record UI progress, process RSS, and retained preview resources.
    RecordRuntimeSnapshot(RecordRuntimeSnapshotStep),
    /// Record Markdown preview geometry in logical points and physical screenshot pixels.
    RecordPreviewGeometry(RecordPreviewGeometryStep),
    RecordTypography(RecordTypographyStep),
    /// Compare current runtime state with a previously recorded snapshot.
    AssertRuntimeSnapshot(AssertRuntimeSnapshotStep),
    /// Trigger a named UI action (e.g. toggle_toc, toggle_split_view).
    Action(ActionStep),
    /// Drag a labelled source node to a labelled target node.
    Drag(DragStep),
    Quit,
}

#[derive(Debug, Deserialize)]
pub struct ExportPngStep {
    pub output_name: String,
}

#[derive(Debug, Deserialize)]
pub struct LaunchStep {
    pub viewport: Option<Viewport>,
    pub logical_viewport: Option<LogicalViewport>,
    #[serde(default = "default_wait_seconds")]
    pub wait_seconds: f64,
}

impl LaunchStep {
    pub fn viewport_size(&self) -> anyhow::Result<(f32, f32)> {
        anyhow::ensure!(
            !(self.viewport.is_some() && self.logical_viewport.is_some()),
            "launch cannot specify both viewport and logical_viewport"
        );
        Ok(self
            .logical_viewport
            .map(|viewport| (viewport.width, viewport.height))
            .or_else(|| {
                self.viewport
                    .map(|viewport| (viewport.width as f32, viewport.height as f32))
            })
            .unwrap_or((1728.0, 1117.0)))
    }
}

#[derive(Debug, Deserialize)]
pub struct WaitStep {
    pub seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct ScreenshotStep {
    pub output_name: String,
    /// Crop the rendered image to this rect (physical pixels, after pixels_per_point scaling).
    pub crop: Option<CropRect>,
}

#[derive(Debug, Deserialize)]
pub struct AssertScreenshotChangedStep {
    pub baseline: String,
    pub current: String,
    pub min_changed_pixels: u64,
}

#[derive(Debug, Deserialize)]
pub struct AssertScreenshotContainsRgbStep {
    pub screenshot: String,
    pub rgb: [u8; 3],
    #[serde(default)]
    pub tolerance: u8,
    pub min_pixels: u64,
}
