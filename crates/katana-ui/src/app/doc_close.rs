use crate::app::*;
use crate::shell::*;

pub(super) trait DocCloseOps {
    fn force_close_document(&mut self, idx: usize);
}

impl DocCloseOps for KatanaApp {
    fn force_close_document(&mut self, idx: usize) {
        if idx < self.state.document.open_documents.len() {
            let closed_doc = self.state.document.open_documents.remove(idx);
            self.remove_closed_document_state(&closed_doc);
            self.update_active_document_after_close(idx);
        }
        self.save_workspace_state();
        self.cleanup_closed_tab_previews();
    }
}

impl KatanaApp {
    fn remove_closed_document_state(&mut self, closed_doc: &katana_core::document::Document) {
        let path_str = closed_doc.path.to_string_lossy().to_string();
        for group in &mut self.state.document.tab_groups {
            group.members.retain(|member| member != &path_str);
        }
        self.state
            .document
            .tab_groups
            .retain(|group| !group.members.is_empty());
        self.state
            .push_recently_closed(closed_doc.path.clone(), closed_doc.is_pinned);
        /* WHY: 閉じた仮想文書の診断を残すと、再読込できないパスへ移動してしまうため。 */
        self.state
            .diagnostics
            .remove_file_diagnostics(&closed_doc.path);
    }

    pub(super) fn update_active_document_after_close(&mut self, closed_idx: usize) {
        self.state.document.active_doc_idx = if self.state.document.open_documents.is_empty() {
            None
        } else {
            let active_idx = self.state.document.active_doc_idx.unwrap_or(0);
            let active_idx = if closed_idx <= active_idx {
                active_idx.saturating_sub(1)
            } else {
                active_idx
            };
            Some(active_idx.min(self.state.document.open_documents.len().saturating_sub(1)))
        };
    }
}
