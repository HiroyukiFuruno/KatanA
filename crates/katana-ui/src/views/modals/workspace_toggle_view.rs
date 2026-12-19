use super::WorkspaceToggleModal;

use eframe::egui;

const MAX_HEIGHT: f32 = 400.0;
pub(super) fn render_body(
    ui: &mut egui::Ui,
    modal: &mut WorkspaceToggleModal<'_>,
    close_modal: &mut bool,
) {
    egui::ScrollArea::vertical()
        .max_height(MAX_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            render_workspace_paths(ui, modal, close_modal);
            ui.separator();
            ui.with_layout(
                egui::Layout::top_down_justified(egui::Align::Center),
                |ui| {
                    super::WorkspaceToggleModal::render_history_open_workspace_btn(
                        ui,
                        modal.action,
                        close_modal,
                    );
                },
            );
        });
}

fn render_workspace_paths(
    ui: &mut egui::Ui,
    modal: &mut WorkspaceToggleModal<'_>,
    close_modal: &mut bool,
) {
    if modal.paths.is_empty() {
        let text = if modal.is_history {
            crate::i18n::I18nOps::get()
                .workspace
                .no_recent_workspaces
                .clone()
        } else {
            crate::i18n::I18nOps::get()
                .workspace
                .no_saved_workspaces
                .clone()
        };
        ui.label(text);
        return;
    }
    let paths = modal.paths;

    for path in paths.iter().rev() {
        super::WorkspaceToggleModal::render_history_item(
            ui,
            path,
            modal.action,
            close_modal,
            modal.is_history,
        );
        ui.add_space(2.0);
    }
}
