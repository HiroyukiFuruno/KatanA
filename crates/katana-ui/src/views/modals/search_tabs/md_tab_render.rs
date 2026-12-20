use crate::app_state::AppAction;
use eframe::egui;

pub(super) fn render_result(
    ui: &mut egui::Ui,
    result: &katana_core::search::SearchResult,
    workspace_root: Option<&std::path::Path>,
    action: &mut AppAction,
) {
    let rel =
        crate::shell_logic::ShellLogicOps::relative_full_path(&result.file_path, workspace_root);
    ui.group(|ui| {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                ui.label(egui::RichText::new(&rel).strong());
                let ln = crate::i18n::I18nOps::get().search.ln_prefix.clone()
                    + &(result.line_number + 1).to_string();
                ui.label(egui::RichText::new(ln).weak());
            })
            .show(ui);
        let job = super::super::utils::SearchUtilsOps::build_snippet_job(ui, result);
        if ui
            .add(egui::Button::selectable(false, job).frame_when_inactive(true))
            .clicked()
        {
            *action = select_action(result);
        }
    });
}

fn select_action(result: &katana_core::search::SearchResult) -> AppAction {
    AppAction::SelectDocumentAndJump {
        path: result.file_path.clone(),
        line: result.line_number,
        byte_range: result.start_col..result.end_col,
    }
}
