use crate::app_state::{AppAction, AppState};
use crate::preview_pane::PreviewPane;
use eframe::egui;
use katana_platform::FilesystemService;
use katana_platform::theme::ThemeColors;

use super::resource_receipt::ResourceReceiptState;
pub(crate) struct TabPreviewCache {
    pub path: std::path::PathBuf,
    pub pane: PreviewPane,
    pub hash: u64,
}

pub(crate) enum ExplorerLoadType {
    Open,
    Refresh,
}

pub(crate) type ExplorerLoadResult =
    Result<katana_core::workspace::Workspace, katana_core::workspace::WorkspaceError>;
pub(crate) type ExplorerLoadMessage = (ExplorerLoadType, std::path::PathBuf, ExplorerLoadResult);

pub(crate) struct ExportTask {
    pub filename: String,
    pub rx: std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>,
    pub open_on_complete: bool,
}

pub(crate) struct PendingHtmlPreviewRefresh {
    pub path: std::path::PathBuf,
    pub due_at: std::time::Instant,
}

pub enum UpdateInstallEvent {
    Progress(katana_core::update::UpdateProgress),
    Finished(Result<katana_core::update::UpdatePreparation, katana_core::update::CheckUpdateError>),
}

#[derive(Default)]
pub(crate) struct ShellPresentation {
    pub(crate) needs_changelog_display: bool,
    pub(crate) show_about: bool,
    pub(crate) update_markdown_cache: egui_commonmark::CommonMarkCache,
    pub(crate) cached_theme: Option<ThemeColors>,
    pub(crate) cached_font_size: Option<f32>,
    pub(crate) cached_font_family: Option<String>,
    pub(crate) settings_preview: PreviewPane,
    pub(crate) office_cache: crate::preview_pane::OfficeCache,
    pub(crate) needs_splash: bool,
    pub(crate) splash_start: Option<std::time::Instant>,
    pub(crate) show_meta_info_for: Option<std::path::PathBuf>,
}
#[derive(Default)]
pub(crate) struct LinterDocuments {
    pub(crate) linter_doc_rx: Option<std::sync::mpsc::Receiver<(String, Result<String, String>)>>,
    pub(crate) linter_docs_cache: std::collections::HashMap<String, String>,
}

pub struct KatanaApp {
    pub(crate) presentation: ShellPresentation,
    pub(crate) linter_docs: LinterDocuments,

    pub(crate) state: AppState,
    pub(crate) fs: FilesystemService,
    pub(crate) pending_action: AppAction,
    pub(crate) tab_previews: Vec<TabPreviewCache>,
    pub(crate) closed_document_preview_memory_pending: bool,
    pub(crate) explorer_rx: Option<std::sync::mpsc::Receiver<ExplorerLoadMessage>>,
    pub(crate) update_rx: Option<
        std::sync::mpsc::Receiver<
            Result<Option<katana_core::update::ReleaseInfo>, katana_core::update::CheckUpdateError>,
        >,
    >,
    pub(crate) changelog_rx: Option<std::sync::mpsc::Receiver<crate::changelog::ChangelogEvent>>,
    pub(crate) update_install_rx: Option<std::sync::mpsc::Receiver<UpdateInstallEvent>>,
    pub(crate) export_tasks: Vec<ExportTask>,
    pub(crate) pending_document_loads: std::collections::VecDeque<std::path::PathBuf>,
    pub(crate) pending_workspace_file_open: Option<std::path::PathBuf>,

    pub(crate) show_update_dialog: bool,
    pub(crate) update_notified: bool,
    pub about_icon: Option<egui::TextureHandle>,
    pub(crate) pending_relaunch: Option<katana_core::update::UpdatePreparation>,
    pub(crate) changelog_sections: Vec<crate::changelog::ChangelogSection>,
    pub(crate) old_app_version: Option<String>,
    /* WHY: Authoring — last known TextEdit cursor range (char-index based).
    Updated each frame by EditorContent before an action is dispatched. */
    pub(crate) editor_cursor_range: Option<egui::text::CCursorRange>,
    /* WHY: Authoring — pending cursor to restore after a buffer transform.
    Set by handle_action_author_markdown; consumed by EditorContent on the next frame. */
    pub(crate) pending_editor_cursor: Option<(usize, usize)>,

    pub(crate) file_dialog: egui_file_dialog::FileDialog,
    pub(crate) pending_dialog_action: Option<AppAction>,
    pub(crate) pending_html_preview_refresh: Option<PendingHtmlPreviewRefresh>,
    pub(crate) html_preview_observer: Option<crate::html_preview_observer::HtmlPreviewObserver>,
    pub(crate) resource_receipt: Option<ResourceReceiptState>,
}
