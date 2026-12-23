#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum UiAction {
    OpenFixtureUrl {
        path: String,
        wait_seconds: f64,
        #[serde(default)]
        expected_error_contains: Option<String>,
    },
    OpenFixtureDocumentUrl {
        path: String,
        timeout_seconds: f64,
        expected_document_format: String,
        expected_document_item_count: usize,
        expected_document_node_kind: String,
    },
    OpenFixtureDocumentErrorUrl {
        path: String,
        timeout_seconds: f64,
        expected_error_contains: String,
    },
    OpenUrl {
        url: String,
        timeout_seconds: f64,
        #[serde(default)]
        expected_error_contains: Option<String>,
    },
    ToggleToc,
    ToggleSplitView,
    ToggleSettings,
    ToggleExplorer,
    ToggleSlideshow,
    ToggleStoryPanel,
    ToggleExportPanel,
    OpenChangelog,
    OpenHelpDemo,
    SelectNextTab,
    SelectDemoTab {
        file_name: String,
    },
    OpenProblemsPanel,
    CloseSearchModal,
    CloseDocSearch,
    CloseActiveDocument {
        wait_seconds: f64,
    },
    CloseAllDocuments {
        wait_seconds: f64,
    },
    RunMixedDocumentCycles {
        html_file_name: String,
        document_file_name: String,
        cycles: u32,
        html_timeout_seconds: f64,
        document_timeout_seconds: f64,
        close_timeout_seconds: f64,
        expected_document_format: String,
        expected_document_item_count: usize,
        expected_document_node_kind: String,
    },
    RefreshDiagnostics,
    RefreshDocument,
    DocumentNext {
        timeout_seconds: f64,
    },
    ResizeWindow {
        width: u32,
        height: u32,
        wait_seconds: f64,
    },
    ApplyLintFixesForActiveFile,
    OpenSettingsTab {
        tab: String,
    },
    ForceOpenAccordion {
        id: String,
    },
    OpenIconsAdvancedPanel,
    ScrollDown {
        amount: f32,
    },
    SetScrollOffset {
        id: String,
        y: f32,
    },
    OpenFirstChangelogSection,
    SetViewMode {
        mode: String,
    },
    RunCommandPalette {
        query: String,
        #[serde(default)]
        katana_mode: bool,
        #[serde(default)]
        execute_first: bool,
        #[serde(default)]
        keystroke_delay_seconds: Option<f64>,
        #[serde(default)]
        pause_after_seconds: Option<f64>,
    },
    RunGlobalSearch {
        query: String,
        tab: String,
        #[serde(default)]
        keystroke_delay_seconds: Option<f64>,
        #[serde(default)]
        pause_after_seconds: Option<f64>,
    },
    RunDocumentSearch {
        query: String,
        #[serde(default)]
        next_count: Option<u32>,
        #[serde(default)]
        keystroke_delay_seconds: Option<f64>,
        #[serde(default)]
        pause_after_seconds: Option<f64>,
    },
    SelectThemePresetInSettings {
        preset: String,
    },
    SlideshowNavigate {
        direction: String,
        steps: u32,
        wait_seconds: f64,
    },
    ClickNode {
        label: String,
        button: ClickButton,
        wait_seconds: f64,
        #[serde(default)]
        expected_bounds: Option<[f32; 4]>,
    },
    HoverAt {
        x: f32,
        y: f32,
        wait_seconds: f64,
    },
    ClickAt {
        x: f32,
        y: f32,
        button: ClickButton,
        wait_seconds: f64,
        #[serde(default)]
        wait_for_html_frame: bool,
    },
    ClickHtmlViewportFraction {
        x_fraction: f32,
        y_fraction: f32,
        button: ClickButton,
        wait_seconds: f64,
        #[serde(default)]
        wait_for_html_frame: bool,
    },
    PressKey {
        key: String,
        wait_seconds: f64,
        #[serde(default)]
        wait_for_html_frame: bool,
    },
    BurstHtmlInput {
        count: u32,
        timeout_seconds: f64,
    },
    ClickRgbRegion {
        rgb: [u8; 3],
        #[serde(default)]
        tolerance: u8,
        min_region_pixels: u64,
        #[serde(default)]
        search_bounds: Option<PngBounds>,
        button: ClickButton,
        wait_seconds: f64,
    },
    TypeText {
        text: String,
        wait_seconds: f64,
    },
    DragByLabel {
        from_label: String,
        to_label: String,
        #[serde(default)]
        move_steps: Option<u32>,
        #[serde(default)]
        hold_seconds: Option<f64>,
        #[serde(default = "default_open_file_wait")]
        wait_seconds: f64,
    },
    ConfirmCurrentDiffReviewFile,
}
