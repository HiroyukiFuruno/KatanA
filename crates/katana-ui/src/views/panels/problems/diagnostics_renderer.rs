mod row;
use crate::app_state::AppAction;
use eframe::egui;
use katana_markdown_linter::rules::markdown::MarkdownDiagnostic;

pub(crate) struct DiagnosticsRendererOps;

impl DiagnosticsRendererOps {
    pub(crate) fn show_file_diagnostics(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        diagnostics: &[katana_markdown_linter::rules::markdown::MarkdownDiagnostic],
        expand_all: Option<bool>,
        content: Option<&str>,
    ) -> Option<crate::app_state::AppAction> {
        let active_diags: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.official_meta.is_some())
            .collect();

        if active_diags.is_empty() {
            return None;
        }

        let filename = path.file_name().unwrap_or_default().to_string_lossy();
        let id = ui.make_persistent_id(path);
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
        if let Some(expand) = expand_all {
            state.set_open(expand);
        }

        let mut action = None;
        let file_batch =
            super::bulk_fixes::ProblemBulkFixOps::file_batch(path, diagnostics, content);
        state
            .show_header(ui, |ui| {
                Self::file_header(ui, &filename, file_batch.as_ref(), &mut action);
            })
            .body(|ui| Self::grid(ui, id, active_diags, path, content, &mut action));
        action
    }
    fn file_header(
        ui: &mut egui::Ui,
        filename: &str,
        batch: Option<&crate::app_action::LintFixBatch>,
        action: &mut Option<AppAction>,
    ) {
        ui.label(egui::RichText::new(filename).strong());
        if let Some(batch) = batch
            && ui
                .button(&crate::i18n::I18nOps::get().status.fix_file_problems)
                .clicked()
        {
            *action = Some(crate::app_state::AppAction::ApplyLintFixesForFiles(vec![
                batch.clone(),
            ]));
        }
    }
    fn grid(
        ui: &mut egui::Ui,
        id: egui::Id,
        active_diags: Vec<&MarkdownDiagnostic>,
        path: &std::path::Path,
        content: Option<&str>,
        action: &mut Option<AppAction>,
    ) {
        const GRID_COLS: usize = 3;
        const GRID_SPACE_X: f32 = 16.0;
        const GRID_SPACE_Y: f32 = 4.0;
        egui::Grid::new(id.with("grid"))
            .num_columns(GRID_COLS)
            .spacing(egui::vec2(GRID_SPACE_X, GRID_SPACE_Y))
            .show(ui, |ui| {
                for diag in active_diags {
                    if let Some(act) = Self::show_diagnostic_row(ui, diag, path, content) {
                        *action = Some(act);
                    }
                }
            });
    }
}
