mod document;
mod local_file;
mod poll;
mod request;

#[cfg(test)]
mod request_poll_tests;

use crate::app::url_source::ValidatedHttpUrl;
use crate::shell::KatanaApp;
use crate::state::HtmlSourceError;

const URL_DOCUMENT_PREFIX: &str = "Katana://URL";
const URL_SOURCE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

impl KatanaApp {
    pub(super) fn handle_open_url(&mut self, ctx: &egui::Context, input: String) {
        if url::Url::parse(input.trim()).is_ok_and(|url| url.scheme() == "file") {
            self.open_local_html_url(&input);
            return;
        }
        let url = match ValidatedHttpUrl::parse(&input) {
            Ok(url) => url,
            Err(error) => {
                self.fail_html_source(HtmlSourceError::InvalidUrl(error));
                return;
            }
        };

        self.fetch_html_url(ctx, url, None);
    }
}

#[cfg(test)]
mod tests;
