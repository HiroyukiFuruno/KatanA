#[derive(Debug, Deserialize)]
pub struct RecordRuntimeSnapshotStep {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct RecordPreviewGeometryStep {
    pub output_name: String,
    /// When present, save the exact rendered frame used for the geometry record.
    pub full_screenshot_output_name: Option<String>,
    pub expected_content_viewport: Viewport,
    pub expected_scroll_y: f32,
    #[serde(default)]
    pub require_clean_interaction_state: bool,
}

#[derive(Debug, Deserialize)]
pub struct RecordTypographyStep {
    pub output_name: String,
    pub required_text: Vec<String>,
    pub expected_content_viewport: Viewport,
    pub expected_scroll_y: f32,
}

#[derive(Debug, Deserialize)]
pub struct AssertRuntimeSnapshotStep {
    pub baseline: String,
    pub max_rss_delta_kib: u64,
    pub min_ui_frame_delta: u64,
    #[serde(default)]
    pub min_html_frames_observed: u64,
    #[serde(default)]
    pub min_document_frames_observed: u64,
    pub max_previews: usize,
    pub max_html_surfaces: usize,
    pub max_document_surfaces: usize,
    pub max_office_workers: usize,
    pub max_frames: usize,
    pub max_textures: usize,
    pub max_cache_entries: usize,
}

#[derive(Debug, Deserialize)]
pub struct DragStep {
    pub from_label: String,
    pub to_label: String,
    /// Number of pointer move frames while dragging. Defaults to 20.
    #[serde(default)]
    pub move_steps: Option<u32>,
    /// Hold time on mouse down before move starts (seconds).
    #[serde(default)]
    pub hold_seconds: Option<f64>,
    /// Pause time after release (seconds).
    #[serde(default = "default_open_file_wait")]
    pub wait_seconds: f64,
}

const fn default_drag_steps() -> u32 {
    20
}

impl DragStep {
    pub fn move_steps(&self) -> u32 {
        self.move_steps.unwrap_or(default_drag_steps())
    }
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ClickButton {
    Primary,
    Secondary,
}

#[derive(Debug, Deserialize)]
pub struct ActionStep {
    pub action: UiAction,
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct LogicalViewport {
    pub width: f32,
    pub height: f32,
}
