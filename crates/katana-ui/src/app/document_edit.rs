use crate::app::doc_search::DocSearchRefresh;
use crate::app::document_preview_policy::DocumentPreviewPolicy;
use crate::app::*;
use crate::shell::KatanaApp;

pub(crate) trait DocumentEditOps {
    fn handle_replace_text(
        &mut self,
        ctx: &eframe::egui::Context,
        span: std::ops::Range<usize>,
        replacement: String,
    );
    fn handle_apply_lint_fixes(
        &mut self,
        ctx: &eframe::egui::Context,
        fixes: Vec<katana_markdown_linter::rules::markdown::DiagnosticFix>,
    );
    fn handle_apply_lint_fixes_for_files(
        &mut self,
        ctx: &eframe::egui::Context,
        batches: Vec<crate::app_action::LintFixBatch>,
    );
}

impl DocumentEditOps for KatanaApp {
    fn handle_replace_text(
        &mut self,
        ctx: &eframe::egui::Context,
        span: std::ops::Range<usize>,
        replacement: String,
    ) {
        let Some((before, path, content)) = self.replace_active_document(span, &replacement) else {
            return;
        };
        let workspace_root = self
            .state
            .workspace
            .data
            .as_ref()
            .map(|ws| ws.root.as_path());
        crate::editor_undo::EditorUndoOps::record_external_change(
            ctx,
            workspace_root,
            &path,
            &before,
            &content,
        );
        self.refresh_after_edit(&path, &content);
    }

    fn handle_apply_lint_fixes(
        &mut self,
        _ctx: &eframe::egui::Context,
        fixes: Vec<katana_markdown_linter::rules::markdown::DiagnosticFix>,
    ) {
        let Some(path) = self.lint_fix_target_path() else {
            return;
        };
        self.handle_apply_lint_fixes_for_files(
            _ctx,
            vec![crate::app_action::LintFixBatch {
                path,
                fixes,
                source: None,
            }],
        );
    }

    fn handle_apply_lint_fixes_for_files(
        &mut self,
        _ctx: &eframe::egui::Context,
        batches: Vec<crate::app_action::LintFixBatch>,
    ) {
        self.open_lint_fix_review(batches);
    }
}

impl KatanaApp {
    fn replace_active_document(
        &mut self,
        span: std::ops::Range<usize>,
        replacement: &str,
    ) -> Option<(String, std::path::PathBuf, String)> {
        let idx = self.state.document.active_doc_idx?;
        let doc = &mut self.state.document.open_documents[idx];
        let before = doc.buffer.clone();
        let mut updated = before.clone();
        updated.replace_range(span, replacement);
        let before_revision = doc.revision;
        doc.update_buffer(updated);
        if doc.revision == before_revision {
            None
        } else {
            Some((before, doc.path.clone(), doc.buffer.clone()))
        }
    }

    pub(super) fn refresh_after_edit(&mut self, path: &std::path::Path, content: &str) {
        DocumentPreviewPolicy::refresh_edited_markdown(self, path, content);
        if self.state.search.doc_search_open {
            self.refresh_doc_search_matches(content);
        }
        self.state.diagnostics.last_buffer_update = Some(std::time::Instant::now());
    }

    fn lint_fix_target_path(&self) -> Option<std::path::PathBuf> {
        let active_path = self.state.active_path()?;
        if !crate::app::LintFixReviewPath::is_review_path(&active_path) {
            return Some(active_path);
        }

        self.state.layout.diff_review.as_ref().and_then(|review| {
            review
                .current_file()
                .map(|file| file.path.clone())
                .or_else(|| review.restore_path.clone())
        })
    }
}
