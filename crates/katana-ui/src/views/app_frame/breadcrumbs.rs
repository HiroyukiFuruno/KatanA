use super::types::*;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use eframe::egui;

const CHEVRON_ICON_SIZE: f32 = 10.0;

impl<'a> Breadcrumbs<'a> {
    pub(crate) fn new(
        app: &'a KatanaApp,
        rel: &'a str,
        ws_root: Option<&'a std::path::Path>,
    ) -> Self {
        Self { app, rel, ws_root }
    }

    pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<AppAction> {
        let mut breadcrumb_action = None;
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if Self::render_virtual_path(ui, self.rel) {
                return;
            }
            let segments = Self::path_segments(self.rel);
            let mut current_path = self
                .ws_root
                .map(std::path::PathBuf::from)
                .unwrap_or_default();
            for (i, seg) in segments.iter().enumerate() {
                self.render_path_segment(
                    ui,
                    i,
                    seg,
                    &mut current_path,
                    segments.len(),
                    &mut breadcrumb_action,
                );
            }
        });
        breadcrumb_action
    }

    fn render_virtual_path(ui: &mut egui::Ui, rel: &str) -> bool {
        if !rel.starts_with("Katana://Demo/") && !rel.starts_with("Katana://LinterDocs/") {
            return false;
        }
        if let Some(name) = rel.split('/').rfind(|s| !s.is_empty()) {
            ui.add(egui::Label::new(egui::RichText::new(name).small()).sense(egui::Sense::hover()));
        }
        true
    }

    fn render_path_segment(
        &self,
        ui: &mut egui::Ui,
        index: usize,
        segment: &str,
        current_path: &mut std::path::PathBuf,
        segment_count: usize,
        action: &mut Option<AppAction>,
    ) {
        if index > 0 {
            ui.add(
                egui::Image::new(crate::Icon::ChevronRight.uri())
                    .tint(ui.visuals().text_color())
                    .fit_to_exact_size(egui::vec2(CHEVRON_ICON_SIZE, CHEVRON_ICON_SIZE)),
            );
        }
        if self.ws_root.is_none() {
            ui.label(egui::RichText::new(segment).small());
            return;
        }
        *current_path = current_path.join(segment);
        if index == segment_count - 1 {
            ui.add(
                egui::Label::new(egui::RichText::new(segment).small()).sense(egui::Sense::hover()),
            );
        } else {
            Self::render_breadcrumb_segment(ui, segment, self.app, current_path, action);
        }
    }

    fn render_breadcrumb_segment(
        ui: &mut egui::Ui,
        seg: &str,
        app: &KatanaApp,
        current_path: &std::path::Path,
        breadcrumb_action: &mut Option<AppAction>,
    ) {
        crate::widgets::MenuButtonOps::show_unframed(ui, egui::RichText::new(seg).small(), |ui| {
            let mut ctx_action = crate::app_state::AppAction::None;

            if let Some(ws) = &app.state.workspace.data
                && let Some(katana_core::workspace::TreeEntry::Directory { children, .. }) =
                    crate::views::panels::tree::TreeLogicOps::find_node_in_tree(
                        &ws.tree,
                        current_path,
                    )
            {
                crate::views::panels::explorer::BreadcrumbMenu::new(children, &mut ctx_action)
                    .show(ui);
            }

            if !matches!(ctx_action, crate::app_state::AppAction::None) {
                *breadcrumb_action = Some(ctx_action);
                ui.close();
            }
        });
    }

    fn path_segments(rel: &str) -> Vec<&str> {
        /* WHY: `Path::display()` uses backslashes on Windows, but breadcrumbs are
         * rendered from a string so both platform separators must be accepted. */
        rel.split(['/', '\\'])
            .filter(|segment| !segment.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Breadcrumbs;

    #[test]
    fn path_segments_accept_windows_separators() {
        assert_eq!(
            Breadcrumbs::path_segments(r"docs\nested\README.md"),
            vec!["docs", "nested", "README.md"]
        );
    }
}
