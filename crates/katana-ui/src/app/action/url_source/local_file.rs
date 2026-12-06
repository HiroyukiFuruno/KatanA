use super::super::file_open::FileOpenOps;
use crate::app::url_source::ValidatedLocalHtmlUrl;
use crate::shell::KatanaApp;
use crate::state::{HtmlSource, HtmlSourceError};

#[cfg(test)]
#[path = "local_file_tests.rs"]
mod tests;

impl KatanaApp {
    pub(super) fn open_local_html_url(&mut self, input: &str) {
        let (path, canonical_url) = match self.resolve_local_html_url(input) {
            Ok(resolved) => resolved,
            Err(error) => {
                self.fail_html_source(error);
                return;
            }
        };
        if katana_core::workspace::TreeEntry::path_is_document(&path) {
            self.open_local_document(path, canonical_url);
            return;
        }
        if let Err(error) = self.open_local_html(path, canonical_url) {
            self.fail_html_source(error);
        }
    }

    fn resolve_local_html_url(
        &self,
        input: &str,
    ) -> Result<(std::path::PathBuf, String), HtmlSourceError> {
        let source = ValidatedLocalHtmlUrl::parse(input).map_err(HtmlSourceError::InvalidUrl)?;
        let path = source
            .path()
            .canonicalize()
            .map_err(|error| HtmlSourceError::LocalFile {
                url: source.as_str().to_owned(),
                reason: error.to_string(),
            })?;
        if !FileOpenOps::is_openable_file(self, &path) {
            return Err(HtmlSourceError::LocalFile {
                url: source.as_str().to_owned(),
                reason: "path is not an openable file".to_owned(),
            });
        }
        let canonical_url = source
            .canonical_url_for(&path)
            .map_err(HtmlSourceError::InvalidUrl)?;
        Ok((path, canonical_url))
    }

    fn open_local_document(&mut self, path: std::path::PathBuf, canonical_url: String) {
        self.state.url_tab.cancel_pending_url_requests();
        self.state.url_tab.input = canonical_url;
        FileOpenOps::open_in_current_workspace(self, path);
        self.state.layout.status_message = None;
    }

    fn open_local_html(
        &mut self,
        path: std::path::PathBuf,
        canonical_url: String,
    ) -> Result<(), HtmlSourceError> {
        let raw_html =
            std::fs::read_to_string(&path).map_err(|error| HtmlSourceError::LocalFile {
                url: canonical_url.clone(),
                reason: error.to_string(),
            })?;
        self.state.url_tab.cancel_pending_url_requests();
        self.state.url_tab.open_source(
            HtmlSource {
                raw_html,
                source_url: canonical_url.clone(),
                origin: canonical_url,
            },
            path.clone(),
        );
        FileOpenOps::open_in_current_workspace(self, path);
        self.state.layout.status_message = None;
        Ok(())
    }
}
