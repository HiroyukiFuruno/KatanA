use super::HtmlBrowserSurface;
use katana_document_viewer::browser_session::{HtmlBrowserNavigation, HtmlBrowserSource};

const MAX_NAVIGATION_HISTORY: usize = 100;

impl HtmlBrowserSurface {
    pub(crate) fn navigate(&mut self, source: HtmlBrowserSource) {
        let origin = source.origin.as_str().to_owned();
        let Some(adapter) = self.adapter.as_ref() else {
            self.navigate_pending(source, origin);
            return;
        };
        let navigation = match HtmlBrowserNavigation::new(source) {
            Ok(navigation) => navigation,
            Err(error) => {
                self.record_failure(
                    "KRR browser",
                    "prepare navigation",
                    origin,
                    error.to_string(),
                );
                return;
            }
        };
        if let Err(error) = adapter.navigate(navigation) {
            self.record_adapter_error("navigate", Some(origin), error);
            return;
        }
        self.pending_navigation_urls.clear();
        self.pending_renderer_session = true;
        self.error = None;
        self.record_navigation(origin);
        self.await_frame();
    }

    fn navigate_pending(&mut self, source: HtmlBrowserSource, origin: String) {
        self.pending_source = Some(source);
        self.document_origin = Some(origin.clone());
        self.pending_navigation_urls.clear();
        self.error = None;
        self.record_navigation(origin);
    }
    pub(super) fn navigation_history(&self) -> Vec<String> {
        self.navigation_history.iter().cloned().collect()
    }

    pub(super) fn record_navigation(&mut self, origin: String) {
        if self.navigation_history.back() == Some(&origin) {
            return;
        }
        self.navigation_history.push_back(origin);
        while self.navigation_history.len() > MAX_NAVIGATION_HISTORY {
            self.navigation_history.pop_front();
        }
    }
}
