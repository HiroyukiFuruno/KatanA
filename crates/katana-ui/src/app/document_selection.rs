use crate::app::doc_search::DocSearchRefresh;
use crate::app::document_preview_policy::DocumentPreviewPolicy;
use crate::app::document_scroll::DocumentScrollOps;
use crate::app::image_document::ImageDocumentOps;
use crate::app::{PreviewOps, WorkspaceOps};
use crate::shell::KatanaApp;

impl KatanaApp {
    pub(super) fn prepare_document_selection(
        &mut self,
        path: &std::path::Path,
        activate: bool,
    ) -> Option<std::path::PathBuf> {
        let previous_active_path = self.state.active_path();
        if activate && previous_active_path.as_deref() != Some(path) {
            /* WHY: action外で完了するファイル選択も、古いURL応答を戻させない。 */
            self.state.url_tab.selection_owner = std::sync::Arc::new(());
        }
        if activate {
            let mut parent = path.parent();
            while let Some(parent_path) = parent {
                if parent_path == std::path::Path::new("") {
                    break;
                }
                self.state
                    .workspace
                    .expanded_directories
                    .insert(parent_path.to_path_buf());
                parent = parent_path.parent();
            }
        }
        previous_active_path
    }

    fn document_render_params(&self) -> (usize, bool) {
        let settings = self.state.config.settings.settings();
        (
            settings.performance.resolved_diagram_concurrency(),
            self.state.search.doc_search_open,
        )
    }

    pub(super) fn open_new_document(
        &mut self,
        path: std::path::PathBuf,
        activate: bool,
        previous_active_path: &Option<std::path::PathBuf>,
    ) {
        let Some(doc) = self.load_selected_document(&path, activate) else {
            return;
        };
        let src = doc.buffer.clone();
        let (concurrency, search_open) = self.document_render_params();
        self.full_refresh_preview(&path, &src, false, concurrency);
        self.state.document.open_documents.push(doc);
        if activate {
            let index = self.state.document.open_documents.len() - 1;
            self.state.document.activate_and_reveal(index);
            self.reset_scroll_for_new_active_path(previous_active_path, &path);
            if search_open {
                self.refresh_doc_search_matches(&src);
            }
        }
        self.state.initialize_tab_split_state(path.clone());
        DocumentPreviewPolicy::select(self, &path, activate);
        self.save_workspace_state();
        self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;
    }

    pub(super) fn select_existing_document(
        &mut self,
        idx: usize,
        path: &std::path::Path,
        activate: bool,
        previous_active_path: &Option<std::path::PathBuf>,
    ) {
        if !activate {
            return;
        }
        self.state.document.activate_and_reveal(idx);
        self.reset_scroll_for_new_active_path(previous_active_path, path);
        if let Some(loaded_doc) =
            ImageDocumentOps::replacement_for_unloaded(&self.fs, &self.state, idx, path)
        {
            self.state.document.open_documents[idx] = loaded_doc;
        }
        let src = self.state.document.open_documents[idx].buffer.clone();
        let (concurrency, _) = self.document_render_params();
        self.full_refresh_preview(path, &src, false, concurrency);
        DocumentPreviewPolicy::select(self, path, true);
        if self.state.search.doc_search_open {
            self.refresh_doc_search_matches(&src);
        }
        self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;
    }

    fn load_selected_document(
        &mut self,
        path: &std::path::Path,
        activate: bool,
    ) -> Option<katana_core::document::Document> {
        if !activate {
            return Some(katana_core::document::Document::new_empty(path));
        }
        match ImageDocumentOps::load_or_create(&self.fs, path) {
            Ok(document) => Some(document),
            Err(error) => {
                self.state.layout.status_message = Some((
                    crate::i18n::I18nOps::tf(
                        &crate::i18n::I18nOps::get().status.cannot_open_file,
                        &[("error", error.to_string().as_str())],
                    ),
                    crate::app_state::StatusType::Error,
                ));
                None
            }
        }
    }
}
