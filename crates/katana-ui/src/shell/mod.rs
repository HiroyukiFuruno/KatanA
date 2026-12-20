#![allow(clippy::useless_vec)]

use katana_platform::FilesystemService;

#[doc(hidden)]
pub use katana_document_viewer::DocumentResourceSnapshot as DocumentResourceSnapshotForTest;

use crate::app_state::{AppAction, AppState};
mod resource_observation;
mod resource_receipt;
mod resource_snapshot;
mod startup_workspace;
mod test_hooks;
mod transient_workspace;
mod types;
pub(crate) use types::{
    ExplorerLoadMessage, ExplorerLoadType, ExportTask, PendingHtmlPreviewRefresh, TabPreviewCache,
};
pub use types::{KatanaApp, UpdateInstallEvent};

pub mod constants;
pub(crate) use constants::*;

pub(crate) const ACTIVITY_RAIL_PADDING: f32 = 8.0;

pub(crate) const TREE_ROW_HEIGHT: f32 = 22.0;
pub(crate) const TREE_FONT_SIZE: f32 = 13.0;
pub(crate) const TREE_INDENT_STEP: f32 = 12.0;
pub(crate) const TREE_ICON_ARROW_GAP: f32 = 4.0;
pub(crate) const TREE_ICON_LABEL_GAP: f32 = 6.0;
pub(crate) const TREE_HOVER_ROUNDING: f32 = 2.0;
pub(crate) const TREE_HOVER_GAMMA: f32 = 0.4;
pub(crate) const TREE_DRAG_GHOST_GAMMA: f32 = 0.7;
pub(crate) const TREE_ACCORDION_LINE_OFFSET: f32 = 6.0;
pub(crate) const TREE_ACCORDION_LINE_WIDTH: f32 = 1.0;
pub(crate) const TREE_ACCORDION_LINE_GAMMA: f32 = 0.2;
pub(crate) const TREE_ACCORDION_LINE_DASH_LENGTH: f32 = 1.0;
pub(crate) const TREE_ACCORDION_LINE_GAP_LENGTH: f32 = 3.0;

pub(crate) const ACTIVE_FILE_HIGHLIGHT_ROUNDING: f32 = 3.0;

impl KatanaApp {
    pub fn new(state: AppState) -> Self {
        tracing::debug!("KatanaApp::new: Start");
        let mut app = Self::new_shell(state);
        app.configure_changelog();
        app.clear_transient_workspace_restore_state();
        tracing::debug!("KatanaApp::new: End");

        startup_workspace::WorkspaceStartupOps::restore_workspace(&mut app);

        app
    }

    fn configure_changelog(&mut self) {
        let current_version = env!("CARGO_PKG_VERSION");
        let mut show_changelog = false;

        {
            let settings_mut = self.state.config.settings.settings_mut();
            if let Some(prev) = &settings_mut.updates.previous_app_version {
                self.old_app_version = Some(prev.clone());
                if prev != current_version {
                    show_changelog = true;
                }
            } else {
                show_changelog = true;
            }
            if show_changelog {
                settings_mut.updates.previous_app_version = Some(current_version.to_string());
            }
        }

        if show_changelog {
            if !self.state.config.try_save_settings() {
                tracing::warn!("Failed to save previous_app_version");
            }
            self.presentation.needs_changelog_display = true;
        }
    }
    fn new_shell(state: AppState) -> Self {
        Self {
            presentation: types::ShellPresentation::new(),
            linter_docs: types::LinterDocuments::default(),
            state,
            fs: FilesystemService::new(),
            pending_action: AppAction::None,
            tab_previews: Vec::new(),
            closed_document_preview_memory_pending: false,
            explorer_rx: None,
            update_rx: None,
            changelog_rx: None,
            update_install_rx: None,
            export_tasks: Vec::new(),
            pending_document_loads: std::collections::VecDeque::new(),
            pending_workspace_file_open: None,
            show_update_dialog: false,
            update_notified: false,
            about_icon: None,
            pending_relaunch: None,
            changelog_sections: Vec::new(),
            old_app_version: None,
            editor_cursor_range: None,
            pending_editor_cursor: None,
            file_dialog: egui_file_dialog::FileDialog::new(),
            pending_dialog_action: None,
            pending_html_preview_refresh: None,
            html_preview_observer: None,
            resource_receipt: resource_receipt::ResourceReceiptState::from_environment(),
        }
    }
    pub fn skip_splash(&mut self) {
        self.presentation.needs_splash = false;
        self.presentation.splash_start = None;
    }

    #[doc(hidden)]
    pub fn open_update_dialog_for_test(&mut self) {
        self.show_update_dialog = true;
    }

    #[doc(hidden)]
    pub fn disable_changelog_display_for_test(&mut self) {
        self.presentation.needs_changelog_display = false;
    }
}

impl KatanaApp {
    pub fn trigger_action(&mut self, action: AppAction) {
        self.pending_action = action;
    }

    pub fn is_foreground_surface_active(&self, ctx: &egui::Context) -> bool {
        self.state.layout.show_settings
            || self.state.layout.show_workspace_panel
            || self.state.layout.show_history_panel
            || self.state.layout.show_slideshow
            || self.state.layout.show_search_modal
            || self.state.layout.group_draft.is_some()
            || self.state.layout.create_fs_node_modal.is_some()
            || self.state.layout.rename_modal.is_some()
            || self.state.layout.delete_modal.is_some()
            || self.state.layout.move_modal.is_some()
            || self.state.command_palette.is_open
            || self.presentation.show_about
            || self.show_update_dialog
            || self.presentation.needs_splash
            || self.presentation.splash_start.is_some()
            || self.presentation.show_meta_info_for.is_some()
            || self.presentation.needs_changelog_display
            || ctx.any_popup_open()
    }
}

#[cfg(test)]
include!("shell_tests.rs");

#[cfg(test)]
#[path = "profile_isolation_regression_tests.rs"]
mod profile_isolation_regression_tests;

impl types::ShellPresentation {
    fn new() -> Self {
        Self {
            needs_splash: !cfg!(test),
            ..Default::default()
        }
    }
}
