#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum VideoFormat {
    Webm,
    Mp4,
}

#[derive(Debug, Deserialize)]
pub struct RecordStartStep {
    pub output_name: String,
    /// Optional output format. Defaults to webm.
    pub format: Option<VideoFormat>,
    /// Optional target fps used for encoding. Defaults to 24.
    pub fps: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct RecordStopStep {}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Deserialize)]
pub struct ScrollStep {
    pub direction: ScrollDirection,
    /// Logical-pixel amount to scroll.
    pub pixels: f32,
    /// Duration for the scroll interaction.
    pub duration_seconds: f64,
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Deserialize)]
pub struct OpenFileStep {
    pub file_name: String,
    #[serde(default = "default_open_file_wait")]
    pub wait_seconds: f64,
    #[serde(default)]
    pub wait_for_html_frame: bool,
    #[serde(default)]
    pub wait_for_document_frame: bool,
    #[serde(default)]
    pub wait_for_local_image_texture: bool,
    #[serde(default)]
    pub max_first_frame_seconds: Option<f64>,
    #[serde(default)]
    pub expected_document_format: Option<String>,
    #[serde(default)]
    pub expected_document_item_count: Option<usize>,
    #[serde(default)]
    pub expected_document_node_kind: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OpenWorkspaceStep {
    pub path: String,
    #[serde(default = "default_open_file_wait")]
    pub wait_seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct AssertActiveDocumentStep {
    pub path_contains: String,
}

#[derive(Debug, Deserialize)]
pub struct AssertDocumentFrameStep {
    pub format: String,
    pub item_count: usize,
    pub node_kind: String,
    pub active_index: usize,
    #[serde(default = "default_async_assert_timeout_seconds")]
    pub timeout_seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct AssertHtmlBrowserOriginStep {
    pub origin_ends_with: String,
    #[serde(default = "default_async_assert_timeout_seconds")]
    pub timeout_seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct AssertHtmlBrowserFrameContainsRgbStep {
    pub rgb: [u8; 3],
    pub min_pixels: u64,
    #[serde(default = "default_async_assert_timeout_seconds")]
    pub timeout_seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct AssertHtmlBrowserDisplayCornersRgbStep {
    pub rgb: [u8; 3],
    #[serde(default)]
    pub tolerance: u8,
}

#[derive(Debug, Deserialize)]
pub struct AssertHttpRequestsStep {
    pub paths: Vec<String>,
    #[serde(default = "default_async_assert_timeout_seconds")]
    pub timeout_seconds: f64,
}

#[derive(Debug, Deserialize)]
pub struct AssertUrlHistoryStep {
    pub origin_suffixes: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AssertDiffReviewStep {
    #[serde(default)]
    pub file_count: Option<usize>,
    #[serde(default)]
    pub target_path_contains: Option<String>,
    #[serde(default)]
    pub before_contains: Option<String>,
    #[serde(default)]
    pub after_contains: Option<String>,
}
