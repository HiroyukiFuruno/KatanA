use super::content::ExplorerContent;
use super::header::ExplorerHeader;
use crate::app_state::AppAction;
use crate::shell_ui::{
    WORKSPACE_SPINNER_INNER_MARGIN, WORKSPACE_SPINNER_OUTER_MARGIN, WORKSPACE_SPINNER_TEXT_MARGIN,
};
use eframe::egui;

pub(crate) struct ExplorerPanel<'a> {
    pub workspace: &'a mut crate::app_state::WorkspaceState,
    pub search: &'a mut crate::app_state::SearchState,
    pub histories: &'a [String],
    pub active_path: Option<&'a std::path::Path>,
    pub tab_groups: &'a [crate::state::document::TabGroup],
    pub action: &'a mut AppAction,
    pub show_vertical_line: bool,
}

impl<'a> ExplorerPanel<'a> {
    pub(crate) fn frame(style: &egui::Style) -> egui::Frame {
        egui::Frame::window(style).inner_margin(egui::Margin::ZERO)
    }

    pub fn new(
        workspace: &'a mut crate::app_state::WorkspaceState,
        search: &'a mut crate::app_state::SearchState,
        histories: &'a [String],
        active_path: Option<&'a std::path::Path>,
        tab_groups: &'a [crate::state::document::TabGroup],
        action: &'a mut AppAction,
        show_vertical_line: bool,
    ) -> Self {
        Self {
            workspace,
            search,
            histories,
            active_path,
            tab_groups,
            action,
            show_vertical_line,
        }
    }

    pub fn show(self, ui: &mut egui::Ui) {
        Self::lock_width(ui);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);

        let is_loading = self.workspace.is_loading;

        ExplorerHeader::new(self.workspace, self.search, self.action).show(ui);

        ui.separator();

        if is_loading {
            Self::spinner(ui);
        } else {
            ExplorerContent::new(
                self.workspace,
                self.search,
                self.histories,
                self.active_path,
                self.tab_groups,
                self.action,
                self.show_vertical_line,
            )
            .show(ui);
        }
    }
    fn lock_width(ui: &mut egui::Ui) {
        let panel_width = ui.available_width();
        ui.set_max_width(panel_width);
        ui.set_min_width(panel_width);
    }
    fn spinner(ui: &mut egui::Ui) {
        ui.add_space(WORKSPACE_SPINNER_OUTER_MARGIN);
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                ui.add_space(WORKSPACE_SPINNER_INNER_MARGIN);
                ui.spinner();
                ui.add_space(WORKSPACE_SPINNER_TEXT_MARGIN);
                ui.label(crate::i18n::I18nOps::get().action.refresh_explorer.clone());
            })
            .show(ui);
    }
}
