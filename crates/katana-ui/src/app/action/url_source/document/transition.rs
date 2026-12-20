use crate::shell::KatanaApp;
use std::path::Path;

impl KatanaApp {
    pub(super) fn migrate_binary_url_target(&mut self, previous: Option<&Path>, next: &Path) {
        let Some(previous) = previous.filter(|previous| *previous != next) else {
            return;
        };
        let documents = &self.state.document.open_documents;
        if documents.iter().any(|doc| doc.path == next) {
            return;
        }
        let Some(index) = documents
            .iter()
            .position(|doc| doc.path == previous && !doc.is_dirty)
        else {
            return;
        };
        /* WHY: 未保存の元HTMLは別タブとして保持し、移行可能なタブだけ所有先を変える。 */
        let pinned = self.state.document.open_documents[index].is_pinned;
        let mut document = katana_core::document::Document::new(next, String::new());
        document.is_pinned = pinned;
        document.is_reference = true;
        self.state.document.open_documents[index] = document;
        self.state.document.replace_path_references(previous, next);
        self.retarget_binary_requests(previous, next);
    }
    fn retarget_binary_requests(&mut self, previous: &Path, next: &Path) {
        /* WHY: 実際に移行したタブだけ後続応答を追従させ、閉じたタブへの応答拒否は維持する。 */
        for request in &mut self.state.url_tab.pending_url_requests {
            if request.target_document.as_deref() == Some(previous) {
                request.target_document = Some(next.to_path_buf());
            }
        }
        self.tab_previews.retain(|preview| preview.path != previous);
        self.state
            .url_tab
            .tabs
            .retain(|tab| tab.document_path != previous);
        self.state.url_tab.active_tab = None;
        self.state
            .url_tab
            .document_tabs
            .retain(|tab| tab.document_path != previous);
    }
}
