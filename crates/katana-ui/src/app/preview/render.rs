use super::PreviewOps;
use crate::app_state::StatusType;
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

    pub(super) fn full_refresh_special_preview(
        &mut self,
        path: &std::path::Path,
        force: bool,
    ) -> bool {
        if katana_core::workspace::TreeEntry::path_is_canvas(path) {
            let pane = Self::get_preview_pane(&mut self.tab_previews, path.to_path_buf());
            pane.update_canvas_path(path, force);
            update_preview_hash(&mut self.tab_previews, path, 0);
            return true;
        }
        if katana_core::workspace::TreeEntry::path_is_document(path) {
            let pane = Self::get_preview_pane(&mut self.tab_previews, path.to_path_buf());
            pane.office_cache = Some(self.presentation.office_cache.clone());
            pane.full_render_document_path(path, force);
            update_preview_hash(&mut self.tab_previews, path, 0);
            return true;
        }
        false
    }

    pub(super) fn full_refresh_html_preview(
        &mut self,
        path: &std::path::Path,
        actual_source: &str,
        hash: u64,
        force: bool,
    ) -> bool {
        let origin = self
            .state
            .url_tab
            .source_for_document(path)
            .map(|source| source.origin.clone());
        let Some(origin) = origin else {
            return false;
        };
        let browser_source = match katana_document_viewer::browser_session::HtmlBrowserSource::new(
            actual_source.to_owned(),
            origin,
        ) {
            Ok(source) => source,
            Err(error) => {
                self.state.layout.status_message = Some((error.to_string(), StatusType::Error));
                return true;
            }
        };
        let pane = Self::get_preview_pane(&mut self.tab_previews, path.to_path_buf());
        pane.full_render_html_source(browser_source, force);
        update_preview_hash(&mut self.tab_previews, path, hash);
        true
    }

    pub(super) fn full_refresh_standard_preview(
        &mut self,
        path: &std::path::Path,
        actual_source: &str,
        hash: u64,
        options: FullPreviewRenderOptions,
    ) {
        let path_buf = path.to_path_buf();
        let pane = Self::get_preview_pane(&mut self.tab_previews, path_buf.clone());
        full_render_preview_pane(pane, path, actual_source, options);
        update_preview_hash(&mut self.tab_previews, &path_buf, hash);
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
