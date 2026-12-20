use crate::app_state::AppAction;
use eframe::egui;

#[path = "terms_view.rs"]
mod terms_view;

pub(crate) struct TermsModal<'a> {
    pub version: &'a str,
    pub pending_action: &'a mut AppAction,
}

impl<'a> TermsModal<'a> {
    pub fn new(version: &'a str, pending_action: &'a mut AppAction) -> Self {
        Self {
            version,
            pending_action,
        }
    }
    pub fn show(self, ui: &mut egui::Ui) {
        terms_view::render(ui, self.version, self.pending_action);
    }
}
