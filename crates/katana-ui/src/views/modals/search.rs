use crate::app_state::{AppAction, SearchState, SearchTab};
use crate::shell_ui::{SEARCH_MODAL_HEIGHT, SEARCH_MODAL_WIDTH};
use eframe::egui;
pub(crate) struct SearchModal<'a> {
    pub search: &'a mut SearchState,
    pub workspace: Option<&'a katana_core::workspace::Workspace>,
    pub is_open: &'a mut bool,
    pub action: &'a mut AppAction,
}

impl<'a> SearchModal<'a> {
    pub fn new(
        search: &'a mut SearchState,
        workspace: Option<&'a katana_core::workspace::Workspace>,
        is_open: &'a mut bool,
        action: &'a mut AppAction,
    ) -> Self {
        Self {
            search,
            workspace,
            is_open,
            action,
        }
    }

    pub fn show(self, ctx: &egui::Context) {
        let mut local_is_open = *self.is_open;
        egui::Window::new(crate::i18n::I18nOps::get().search.modal_title.clone())
            .open(&mut local_is_open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(SEARCH_MODAL_WIDTH, SEARCH_MODAL_HEIGHT))
            .show(ctx, |ui| {
                Self::render_window(ui, self.search, self.workspace, self.action)
            });

        *self.is_open = local_is_open;
    }

    fn render_window(
        ui: &mut egui::Ui,
        search: &mut SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        action: &mut AppAction,
    ) {
        Self::render_tabs(ui, search);
        ui.separator();
        match search.active_tab {
            SearchTab::FileName => {
                super::search_tabs::FilenameTabOps::show_filename_tab(ui, search, workspace, action)
            }
            SearchTab::MarkdownContent => {
                super::search_tabs::MdTabOps::show_md_tab(ui, search, workspace, action)
            }
        }
    }

    fn render_tabs(ui: &mut egui::Ui, search: &mut SearchState) {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                let labels = &crate::i18n::I18nOps::get().search;
                Self::tab_button(ui, search, SearchTab::FileName, &labels.tab_file_name);
                Self::tab_button(
                    ui,
                    search,
                    SearchTab::MarkdownContent,
                    &labels.tab_markdown_content,
                );
            })
            .show(ui);
    }
    fn tab_button(ui: &mut egui::Ui, search: &mut SearchState, tab: SearchTab, label: &str) {
        if ui
            .add(
                egui::Button::selectable(search.active_tab == tab, label).frame_when_inactive(true),
            )
            .clicked()
        {
            search.active_tab = tab;
            search.focus_requested = false;
        }
    }
}
