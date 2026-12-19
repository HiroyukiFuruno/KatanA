#![allow(unused_imports)]
#![allow(dead_code)]
use crate::app::*;
use crate::shell::*;

use crate::app::doc_close::DocCloseOps;
use crate::app::doc_search::DocSearchRefresh;
use crate::app::document_scroll::DocumentScrollOps;
use crate::preview_pane::{PreviewPane, image_perf::ImagePerf};
use crate::shell_logic::ShellLogicOps;
use katana_platform::FilesystemService;

use crate::app_state::*;

pub(crate) use super::document_contract::DocumentOps;

impl DocumentOps for KatanaApp {
    fn handle_select_document(&mut self, path: std::path::PathBuf, activate: bool) {
        ImagePerf::selection(&path, activate);
        let previous_active_path = self.prepare_document_selection(&path, activate);
        if let Some(idx) = self
            .state
            .document
            .open_documents
            .iter()
            .position(|d| d.path == path)
        {
            self.select_existing_document(idx, &path, activate, &previous_active_path);
            return;
        }
        self.open_new_document(path, activate, &previous_active_path);
    }

    fn force_close_document(&mut self, idx: usize) {
        DocCloseOps::force_close_document(self, idx);
    }

    fn handle_update_buffer(&mut self, content: String) {
        let Some(idx) = self.state.document.active_doc_idx else {
            return;
        };
        if katana_core::workspace::TreeEntry::path_is_canvas(
            &self.state.document.open_documents[idx].path,
        ) {
            return;
        }
        let (path, changed) = {
            let doc = &mut self.state.document.open_documents[idx];
            let before_revision = doc.revision;
            doc.update_buffer(content.clone());
            (doc.path.clone(), doc.revision != before_revision)
        };
        if !changed {
            return;
        }
        self.refresh_after_edit(&path, &content);
    }

    fn handle_save_document(&mut self) {
        let Some(idx) = self.state.document.active_doc_idx else {
            return;
        };
        if katana_core::workspace::TreeEntry::path_is_canvas(
            &self.state.document.open_documents[idx].path,
        ) {
            return;
        }
        if !self.state.document.open_documents[idx].is_dirty {
            return;
        }
        self.save_document_at(idx);
    }
}

impl KatanaApp {
    fn save_document_at(&mut self, idx: usize) {
        use crate::state::document::VirtualPathExt as _;
        if self.state.document.open_documents[idx]
            .path
            .is_virtual_path()
        {
            self.state.document.open_documents[idx].is_dirty = false;
            return;
        }

        if let Err(error) = self
            .fs
            .save_document(&mut self.state.document.open_documents[idx])
        {
            self.set_save_failed_status(error);
            return;
        }

        self.state.layout.status_message = Some((
            crate::i18n::I18nOps::get().status.saved.clone(),
            crate::app_state::StatusType::Success,
        ));
        let path = self.state.document.open_documents[idx].path.clone();
        if katana_core::workspace::TreeEntry::path_is_html(&path) {
            self.schedule_html_preview_refresh(&path);
        }
        self.pending_action = crate::app_state::AppAction::RefreshDiagnostics; /* WHY: FB32 */
    }

    fn set_save_failed_status(&mut self, error: impl std::fmt::Display) {
        self.state.layout.status_message = Some((
            crate::i18n::I18nOps::tf(
                &crate::i18n::I18nOps::get().status.save_failed,
                &[("error", &error.to_string())],
            ),
            crate::app_state::StatusType::Error,
        ));
    }
}
