use crate::app::PreviewOps;
use crate::app_state::StatusType;
use crate::shell::KatanaApp;
use crate::state::HtmlSource;

impl KatanaApp {
    pub(super) fn replace_html_document_with_source(
        &mut self,
        source: HtmlSource,
        document_path: std::path::PathBuf,
        previous_path: Option<std::path::PathBuf>,
    ) {
        let (target_document_index, document_index) =
            self.html_navigation_indices(&document_path, previous_path.as_deref());
        let Some(browser_source) = self.html_browser_source(&source, target_document_index) else {
            return;
        };
        if let Some(index) = target_document_index {
            self.state.document.activate_and_reveal(index);
            self.full_refresh_html_source(&document_path, browser_source);
            return;
        }
        self.apply_html_document_state(source, document_path, document_index, browser_source);
    }

    fn html_navigation_indices(
        &self,
        document_path: &std::path::Path,
        previous_path: Option<&std::path::Path>,
    ) -> (Option<usize>, Option<usize>) {
        let target = self
            .state
            .document
            .open_documents
            .iter()
            .position(|document| document.path == document_path);
        let document = target.or_else(|| {
            previous_path.and_then(|path| {
                self.state
                    .document
                    .open_documents
                    .iter()
                    .position(|document| document.path == path)
            })
        });
        let collision = target.filter(|_| previous_path.is_some_and(|path| path != document_path));
        (collision, document)
    }

    fn html_browser_source(
        &mut self,
        source: &HtmlSource,
        target_collision: Option<usize>,
    ) -> Option<katana_document_viewer::browser_session::HtmlBrowserSource> {
        let browser_html = target_collision
            .map(|index| self.state.document.open_documents[index].buffer.clone())
            .unwrap_or_else(|| source.raw_html.clone());
        match katana_document_viewer::browser_session::HtmlBrowserSource::new(
            browser_html,
            source.origin.clone(),
        ) {
            Ok(source) => Some(source),
            Err(error) => {
                self.state.layout.status_message = Some((error.to_string(), StatusType::Error));
                None
            }
        }
    }

    fn apply_html_document_state(
        &mut self,
        source: HtmlSource,
        document_path: std::path::PathBuf,
        document_index: Option<usize>,
        browser_source: katana_document_viewer::browser_session::HtmlBrowserSource,
    ) {
        let (was_open, index, previous_path) =
            self.replace_html_document_record(&source, &document_path, document_index);
        self.state.document.activate_and_reveal(index);
        if previous_path != document_path {
            self.state
                .document
                .replace_path_references(&previous_path, &document_path);
            super::html_navigation::preserve_html_preview_session(
                &mut self.tab_previews,
                &previous_path,
                &document_path,
            );
        }
        if !was_open {
            self.state.initialize_tab_split_state(document_path.clone());
        }
        self.full_refresh_html_source(&document_path, browser_source);
    }

    fn replace_html_document_record(
        &mut self,
        source: &HtmlSource,
        document_path: &std::path::Path,
        document_index: Option<usize>,
    ) -> (bool, usize, std::path::PathBuf) {
        let was_open = document_index.is_some();
        let index = document_index.unwrap_or_else(|| {
            self.state
                .document
                .open_documents
                .push(katana_core::document::Document::new(
                    document_path.to_path_buf(),
                    source.raw_html.clone(),
                ));
            self.state.document.open_documents.len() - 1
        });
        let previous_path = self.state.document.open_documents[index].path.clone();
        let is_remote =
            source.origin.starts_with("http://") || source.origin.starts_with("https://");
        let pinned = self.state.document.open_documents[index].is_pinned;
        self.state.document.open_documents[index] = katana_core::document::Document::new(
            document_path.to_path_buf(),
            source.raw_html.clone(),
        );
        self.state.document.open_documents[index].is_pinned = pinned;
        self.state.document.open_documents[index].is_reference = is_remote;
        (was_open, index, previous_path)
    }
}
