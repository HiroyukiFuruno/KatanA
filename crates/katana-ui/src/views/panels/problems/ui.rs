use super::types::*;
use crate::app_state::AppState;
use eframe::egui;

const SPACING: f32 = 4.0;
impl<'a> ProblemsPanel<'a> {
    pub fn new(
        state: &'a mut AppState,
        pending_action: &'a mut crate::app_state::AppAction,
    ) -> Self {
        Self {
            state,
            pending_action,
        }
    }

    pub fn show(mut self, ui: &mut egui::Ui) {
        if !self.state.diagnostics.is_panel_open {
            return;
        }

        let response = egui::Panel::bottom("problems_panel")
            .resizable(true)
            .min_size(100.0)
            .show_inside(ui, |ui| {
                ui.add_space(SPACING);
                crate::widgets::AlignCenter::new()
                    .shrink_to_fit(true)
                    .content(|ui| {
                        self.header(ui);
                    })
                    .show(ui);
                ui.separator();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.list(ui));
            });
        ui.painter().line_segment(
            [
                response.response.rect.left_top(),
                response.response.rect.right_top(),
            ],
            ui.visuals().window_stroke(),
        );
    }
    fn header(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.expand_buttons(ui);
            const TITLE_BOTTOM_MARGIN: f32 = 8.0;
            ui.add_space(TITLE_BOTTOM_MARGIN);

            ui.heading(
                crate::i18n::I18nOps::get()
                    .status
                    .problems_panel_title
                    .clone(),
            );
            super::scope::ProblemScopeOps::render_toggle(ui, self.state);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.actions(ui)
            });
        });
    }
    fn expand_buttons(&mut self, ui: &mut egui::Ui) {
        for (icon, expand) in [
            (crate::Icon::ExpandAll, true),
            (crate::Icon::CollapseAll, false),
        ] {
            if ui
                .add(icon.button(ui, crate::icon::IconSize::Small))
                .clicked()
            {
                self.state.diagnostics.expand_all = Some(expand);
            }
        }
    }
    fn actions(&mut self, ui: &mut egui::Ui) {
        let status = &crate::i18n::I18nOps::get().status;
        if ui.button(&status.problems_panel_close).clicked() {
            self.state.diagnostics.is_panel_open = false;
        }
        let visible_paths = super::scope::ProblemScopeOps::visible_paths(self.state);
        let batches = super::bulk_fixes::ProblemBulkFixOps::batches_for_paths(
            &self.state.diagnostics.problems,
            &self.state.diagnostics,
            &visible_paths,
        );
        if !batches.is_empty() && ui.button(&status.fix_all_detected_problems).clicked() {
            *self.pending_action = crate::app_state::AppAction::ApplyLintFixesForFiles(batches);
        }
    }
    fn list(&mut self, ui: &mut egui::Ui) {
        let visible_paths = super::scope::ProblemScopeOps::visible_paths(self.state);
        let total = self
            .state
            .diagnostics
            .total_problems_for_paths(&visible_paths);
        if total == 0 {
            ui.label(
                egui::RichText::new(crate::i18n::I18nOps::get().status.no_problems_found.clone())
                    .weak(),
            );
        } else {
            for path in visible_paths {
                self.file(ui, path.as_path());
            }
            self.state.diagnostics.expand_all = None;
        }
    }
    fn file(&mut self, ui: &mut egui::Ui, path: &std::path::Path) {
        let expand_all = self.state.diagnostics.expand_all;
        let Some(diagnostics) = self.state.diagnostics.problems.get(path) else {
            return;
        };
        let open_content = self
            .state
            .document
            .open_documents
            .iter()
            .find(|d| d.path == path && (d.is_loaded || d.is_dirty))
            .map(|d| d.buffer.as_str());
        let content = self
            .state
            .diagnostics
            .content_snapshot(path)
            .or(open_content);

        if let Some(action) =
            super::diagnostics_renderer::DiagnosticsRendererOps::show_file_diagnostics(
                ui,
                path,
                diagnostics,
                expand_all,
                content,
            )
        {
            *self.pending_action = action;
        }
        ui.add_space(SPACING);
    }
}
