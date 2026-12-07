use crate::app::image_document::ImageDocumentOps;
use crate::app::*;
use crate::app_state::*;
use crate::shell::*;

const HTML_PREVIEW_REFRESH_DELAY_MS: u64 = 250;

#[cfg(test)]
#[path = "refresh_content_tests.rs"]
mod tests;

impl KatanaApp {
    pub(crate) fn schedule_html_preview_refresh(&mut self, path: &std::path::Path) {
        self.pending_html_preview_refresh = Some(crate::shell::PendingHtmlPreviewRefresh {
            path: path.to_path_buf(),
            due_at: std::time::Instant::now()
                + std::time::Duration::from_millis(HTML_PREVIEW_REFRESH_DELAY_MS),
        });
    }

    fn refresh_source_url_for_document(&self, path: &std::path::Path) -> Option<String> {
        self.state
            .url_tab
            .document_source_url_for_document(path)
            .map(ToOwned::to_owned)
            .or_else(|| {
                self.state
                    .url_tab
                    .source_for_document(path)
                    .filter(|source| {
                        source.source_url.starts_with("http://")
                            || source.source_url.starts_with("https://")
                    })
                    .map(|source| source.source_url.clone())
            })
    }

    /// Apply freshly read file content, handling hash checks and dirty-doc logic.
    pub(super) fn apply_refreshed_content(
        &mut self,
        ctx: &egui::Context,
        idx: usize,
        path: &std::path::Path,
        new_content: String,
        is_manual: bool,
    ) {
        let did_update_buffer = self.apply_disk_refresh_state(idx, new_content, is_manual);
        if is_manual {
            self.reset_preview_caches(ctx);
        }
        if did_update_buffer && !is_manual && katana_core::workspace::TreeEntry::path_is_html(path)
        {
            self.schedule_html_preview_refresh(path);
        } else if did_update_buffer || is_manual {
            let concurrency = self
                .state
                .config
                .settings
                .settings()
                .performance
                .resolved_diagram_concurrency();
            let buffer_clone = self.state.document.open_documents[idx].buffer.clone();
            self.full_refresh_preview(path, &buffer_clone, true, concurrency);
        }
    }

    fn apply_disk_refresh_state(&mut self, idx: usize, content: String, manual: bool) -> bool {
        let new_hash = katana_core::document::DocumentOps::compute_hash(&content);
        let status = &crate::i18n::I18nOps::get().status;
        let doc = &mut self.state.document.open_documents[idx];
        let (did_update, status) =
            match (doc.last_imported_disk_hash == Some(new_hash), doc.is_dirty) {
                (true, _) => (
                    false,
                    manual.then(|| (status.refresh_no_changes.clone(), StatusType::Success)),
                ),
                (false, true) if doc.pending_dirty_warning_hash != Some(new_hash) => {
                    doc.pending_dirty_warning_hash = Some(new_hash);
                    (
                        false,
                        Some((status.refresh_skipped_dirty.clone(), StatusType::Warning)),
                    )
                }
                (false, true) => (false, None),
                (false, false) => {
                    doc.replace_from_disk(content);
                    (
                        true,
                        Some((status.refresh_success.clone(), StatusType::Success)),
                    )
                }
            };
        if let Some(status) = status {
            self.state.layout.status_message = Some(status);
        }
        did_update
    }

    fn reset_preview_caches(&mut self, ctx: &egui::Context) {
        use katana_platform::cache::CacheFacade;
        katana_platform::cache::DefaultCacheService::default().clear_diagram_cache();
        ctx.forget_all_images();
        crate::icon::IconRegistry::install(ctx);
        for tab in &mut self.tab_previews {
            tab.hash = 0;
            for viewer in tab.pane.viewer_states.iter_mut() {
                viewer.texture = None;
            }
            tab.pane.fullscreen_viewer_state.texture = None;
        }
    }

    pub(super) fn handle_action_refresh_diagrams(&mut self, ctx: &egui::Context) {
        self.reset_preview_caches(ctx);
        let Some(doc) = self.state.active_document_mut() else {
            return;
        };
        let path = doc.path.clone();
        let src = doc.buffer.clone();
        let concurrency = self
            .state
            .config
            .settings
            .settings()
            .performance
            .resolved_diagram_concurrency();
        self.full_refresh_preview(&path, &src, true, concurrency);
    }

    pub(super) fn handle_action_refresh_document(&mut self, ctx: &egui::Context, is_manual: bool) {
        let Some(idx) = self.state.document.active_doc_idx else {
            return;
        };
        let path = self.state.document.open_documents[idx].path.clone();
        if self.retry_failed_url_source(ctx, &path, is_manual) {
            return;
        }
        if let Some(source) = self.refresh_source_url_for_document(&path) {
            match crate::app::url_source::ValidatedHttpUrl::parse(&source) {
                Ok(url) => self.fetch_html_url_for_refresh(ctx, url, Some(path), is_manual),
                Err(error) => self
                    .state
                    .url_tab
                    .fail(crate::state::HtmlSourceError::InvalidUrl(error)),
            }
            return;
        }
        self.refresh_non_url_document(ctx, idx, &path, is_manual);
    }

    fn refresh_non_url_document(
        &mut self,
        ctx: &egui::Context,
        idx: usize,
        path: &std::path::Path,
        is_manual: bool,
    ) {
        if path.to_string_lossy().starts_with("Katana://") {
            if is_manual {
                /* WHY: For virtual documents, manual refresh should retry rendering after missing dependencies are installed. */
                self.handle_action_refresh_diagrams(ctx);
            }
            return;
        }
        if let Some((src, concurrency)) = ImageDocumentOps::refresh_payload(&self.state, idx, path)
        {
            self.full_refresh_preview(path, &src, is_manual, concurrency);
            return;
        }
        if katana_core::workspace::TreeEntry::path_is_canvas(path)
            || katana_core::workspace::TreeEntry::path_is_document(path)
        {
            /* WHY: Automatic refreshes preserve navigation for unchanged binary revisions. */
            self.full_refresh_preview(path, "", is_manual, 1);
            return;
        }
        self.refresh_local_text_document(ctx, idx, path, is_manual);
    }

    fn refresh_local_text_document(
        &mut self,
        ctx: &egui::Context,
        idx: usize,
        path: &std::path::Path,
        is_manual: bool,
    ) {
        match std::fs::read_to_string(path) {
            Ok(new_content) => self.apply_refreshed_content(ctx, idx, path, new_content, is_manual),
            Err(e) => {
                let msg = crate::i18n::I18nOps::get()
                    .status
                    .refresh_failed
                    .replace("{error}", &e.to_string());
                self.state.layout.status_message = Some((msg, StatusType::Error));
            }
        }
    }
}
