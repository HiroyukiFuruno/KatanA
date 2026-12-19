use super::types::*;
use crate::app_state::ViewMode;
use crate::shell::KatanaApp;
use crate::views::panels::preview::PreviewSidePanels;
use eframe::egui;

impl<'a> CentralContent<'a> {
    pub(crate) fn new(app: &'a mut KatanaApp) -> Self {
        Self { app }
    }

    pub(crate) fn show(self, ui: &mut egui::Ui) {
        let app = self.app;
        if Self::slideshow_owns_document_surface(app) {
            return;
        }
        let current_mode = app.state.active_view_mode();
        if let Some(path) = app.state.active_document().map(|d| d.path.clone())
            && Self::render_special_document(ui, app, &path)
        {
            return;
        }
        Self::render_preview_side_panels(ui, app);
        if app.state.active_document().is_none() && current_mode != ViewMode::PreviewOnly {
            egui::CentralPanel::default().show_inside(ui, |ui| {
                crate::views::panels::dashboard::DashboardView::new(app).show(ui, app);
            });
            return;
        }

        if current_mode == ViewMode::Split {
            Self::render_split_mode(ui, app);
            return;
        }

        Self::render_single_mode(ui, app, current_mode);
    }

    fn slideshow_owns_document_surface(app: &KatanaApp) -> bool {
        app.state.layout.show_slideshow
            && app
                .state
                .active_document()
                .map(|d| d.path.clone())
                .and_then(|path| app.tab_previews.iter().find(|preview| preview.path == path))
                .is_some_and(|preview| preview.pane.is_pptx_document_surface())
    }

    fn render_special_document(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        path: &std::path::Path,
    ) -> bool {
        let path_string = path.to_string_lossy();
        if path_string.starts_with("Katana://ChangeLog") {
            Self::render_changelog(ui, app);
            return true;
        }
        if Self::handle_lint_fix_review_tab(ui, app, path) {
            return true;
        }
        if path_string.starts_with("Katana://Welcome") || path_string.starts_with("Katana://Guide")
        {
            Self::render_welcome(ui, app);
            return true;
        }
        false
    }

    fn render_changelog(ui: &mut egui::Ui, app: &mut KatanaApp) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            crate::changelog::ChangelogOps::render_release_notes_tab(
                ui,
                &app.changelog_sections,
                app.changelog_rx.is_some(),
                app.state
                    .config
                    .settings
                    .settings()
                    .layout
                    .accordion_vertical_line,
            );
        });
    }

    fn render_welcome(ui: &mut egui::Ui, app: &mut KatanaApp) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            crate::views::layout::split::PreviewOnly::new(ui, app).show();
        });
    }

    fn render_preview_side_panels(ui: &mut egui::Ui, app: &mut KatanaApp) {
        if app.state.layout.show_slideshow {
            return;
        }
        PreviewSidePanels::new(app).show(ui);
    }

    fn handle_lint_fix_review_tab(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        doc_path: &std::path::Path,
    ) -> bool {
        if crate::app::LintFixReviewPath::is_review_path(doc_path) {
            if let Some(review) = app.state.layout.diff_review.as_mut() {
                egui::CentralPanel::default().show_inside(ui, |ui| {
                    if let Some(action) =
                        crate::views::modals::diff_review::DiffReviewModal::new(review)
                            .show_in_tab(ui)
                    {
                        app.pending_action = action;
                    }
                });
            }
            return true;
        }
        false
    }

    fn render_split_mode(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let split_dir = app.state.active_split_direction();
        let pane_order = app.state.active_pane_order();
        let ctx = ui.ctx().clone();
        crate::views::layout::split::SplitMode::new(&ctx, app, split_dir, pane_order).show(ui);
    }

    fn render_single_mode(ui: &mut egui::Ui, app: &mut KatanaApp, current_mode: ViewMode) {
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ui.ctx().global_style()).inner_margin(0.0))
            .show_inside(ui, |ui| match current_mode {
                ViewMode::CodeOnly => Self::render_code_mode(ui, app),
                ViewMode::PreviewOnly => {
                    crate::views::layout::split::PreviewOnly::new(ui, app).show()
                }
                ViewMode::Split => {}
            });
    }

    fn render_code_mode(ui: &mut egui::Ui, app: &mut KatanaApp) {
        crate::views::panels::editor::EditorContent::new(
            app.state.document.active_document(),
            app.state
                .workspace
                .data
                .as_ref()
                .map(|ws| ws.root.as_path()),
            &mut app.state.scroll,
            &mut app.pending_action,
            false,
            &app.state.search.doc_search_matches,
            app.state.search.doc_search_active_index,
            &mut app.editor_cursor_range,
            app.pending_editor_cursor.take(),
            app.state
                .document
                .active_document()
                .map(|doc| app.state.diagnostics.get_file_diagnostics(&doc.path))
                .unwrap_or(&[]),
        )
        .show(ui);
    }
}

#[cfg(test)]
#[path = "central_content_tests.rs"]
mod central_content_tests;
