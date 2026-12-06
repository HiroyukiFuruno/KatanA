use super::PreviewOps;
use crate::preview_pane::PreviewPane;
use crate::shell::{KatanaApp, TabPreviewCache};

impl KatanaApp {
    pub(crate) fn force_refresh_preview(&mut self, path: &std::path::Path, source: &str) {
        let concurrency = self
            .state
            .config
            .settings
            .settings()
            .performance
            .resolved_diagram_concurrency();
        self.full_refresh_preview(path, source, true, concurrency);
    }
}

pub(super) fn preview_hash_for_path(
    previews: &[TabPreviewCache],
    path: &std::path::Path,
) -> Option<u64> {
    previews
        .iter()
        .find(|tab| tab.path == path)
        .map(|tab| tab.hash)
}

pub(super) fn update_preview_hash(
    previews: &mut [TabPreviewCache],
    path: &std::path::Path,
    hash: u64,
) {
    if let Some(tab) = previews.iter_mut().find(|tab| tab.path == path) {
        tab.hash = hash;
    }
}

pub(super) fn update_preview_pane(
    pane: &mut PreviewPane,
    path: &std::path::Path,
    source: &str,
    is_html: bool,
) {
    if katana_core::workspace::TreeEntry::path_is_canvas(path) {
        pane.update_canvas_source(source, path);
    } else if is_html {
        pane.update_html_document_sections(source, path);
    } else {
        pane.update_markdown_sections(source, path);
    }
}

pub(super) struct FullPreviewRenderOptions {
    pub is_html: bool,
    pub force: bool,
    pub concurrency: usize,
    pub cache: std::sync::Arc<dyn katana_platform::CacheFacade>,
}

pub(super) fn full_render_preview_pane(
    pane: &mut PreviewPane,
    path: &std::path::Path,
    source: &str,
    options: FullPreviewRenderOptions,
) {
    if katana_core::workspace::TreeEntry::path_is_canvas(path) {
        pane.update_canvas_source(source, path);
    } else if options.is_html {
        pane.full_render_html_document(source, path, options.force);
    } else {
        pane.full_render(
            source,
            path,
            options.cache,
            options.force,
            options.concurrency,
        );
    }
}
