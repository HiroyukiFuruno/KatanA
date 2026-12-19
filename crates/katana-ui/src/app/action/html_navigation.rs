use crate::app::url_source::ValidatedHttpUrl;
use crate::app_state::StatusType;
use crate::shell::KatanaApp;
use crate::state::{HtmlSource, HtmlSourceError};

impl KatanaApp {
    pub(crate) fn poll_html_browser_navigation(&mut self, ctx: &egui::Context) {
        let Some(active_path) = self.state.active_path() else {
            return;
        };
        while let Some(navigation) = self
            .tab_previews
            .iter_mut()
            .find(|preview| preview.path == active_path)
            .and_then(|preview| preview.pane.take_html_browser_navigation())
        {
            self.handle_html_navigation(ctx, active_path.clone(), navigation);
        }
    }

    fn handle_html_navigation(
        &mut self,
        ctx: &egui::Context,
        active_path: std::path::PathBuf,
        navigation_url: String,
    ) {
        let url = match url::Url::parse(&navigation_url) {
            Ok(url) => url,
            Err(error) => {
                self.state.layout.status_message = Some((
                    format!("Invalid HTML navigation URL: {error}"),
                    StatusType::Error,
                ));
                return;
            }
        };
        match url.scheme() {
            "file" => self.navigate_html_file(active_path, url),
            "http" | "https" => match ValidatedHttpUrl::parse(url.as_str()) {
                Ok(url) => self.fetch_html_url(ctx, url, Some(active_path)),
                Err(error) => self.fail_html_source(HtmlSourceError::InvalidUrl(error)),
            },
            scheme => {
                self.state.layout.status_message = Some((
                    format!("Unsupported HTML navigation scheme: {scheme}"),
                    StatusType::Error,
                ))
            }
        }
    }

    fn navigate_html_file(&mut self, active_path: std::path::PathBuf, url: url::Url) {
        let path = match url.to_file_path() {
            Ok(path) => path,
            Err(()) => {
                self.state.layout.status_message = Some((
                    "HTML navigation contained an invalid file URL".to_string(),
                    StatusType::Error,
                ));
                return;
            }
        };
        match std::fs::read_to_string(&path) {
            Ok(raw_html) => self.replace_html_document(
                HtmlSource {
                    raw_html,
                    source_url: url.to_string(),
                    origin: url.to_string(),
                },
                path,
                Some(active_path),
            ),
            Err(error) => {
                self.state.layout.status_message = Some((
                    format!("Failed to load HTML navigation: {error}"),
                    StatusType::Error,
                ))
            }
        }
    }

    pub(super) fn replace_html_document(
        &mut self,
        source: HtmlSource,
        document_path: std::path::PathBuf,
        previous_path: Option<std::path::PathBuf>,
    ) {
        self.replace_html_document_with_source(source, document_path, previous_path);
    }
}

pub(super) fn preserve_html_preview_session(
    previews: &mut Vec<crate::shell::TabPreviewCache>,
    previous_path: &std::path::Path,
    document_path: &std::path::Path,
) {
    previews.retain(|preview| preview.path != document_path);
    if let Some(preview) = previews
        .iter_mut()
        .find(|preview| preview.path == previous_path)
    {
        preview.path = document_path.to_path_buf();
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "html_navigation_diagnostics.rs"]
mod diagnostics;

#[cfg(test)]
mod tests;
