/* WHY: Specialized logic for Markdown search tab rendering to keep the codebase modular and organized. */

use crate::app_state::AppAction;
use crate::state::SearchParams;
use eframe::egui;

#[path = "md_tab_render.rs"]
mod md_tab_render;

const MD_SEARCH_LIMIT: usize = 50;
const MD_SEARCH_HISTORY_LIMIT: usize = 10;

pub struct MdTabOps;

impl MdTabOps {
    pub(crate) fn show_md_tab(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        action: &mut AppAction,
    ) {
        let (response, history_changed) = Self::render_search_bar(ui, search);
        let workspace_root = workspace.map(|workspace| workspace.root.clone());
        let current_params = (search.md_search.clone(), workspace_root);
        if Self::should_refresh(search, &response, history_changed, ui, &current_params) {
            Self::refresh_results(search, workspace, current_params, true);
        }
        Self::render_history(ui, search, workspace);
        Self::render_results(ui, search, workspace, action);
    }

    fn render_search_bar(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
    ) -> (egui::Response, bool) {
        let response = crate::widgets::SearchBar::new(&mut search.md_search)
            .hint_text(crate::i18n::I18nOps::get().search.md_query_hint.clone())
            .id_source("search_tabs_md_search_bar")
            .show(ui);
        let history_changed =
            super::history::SearchHistoryUiOps::apply_keyboard_navigation(ui, &response, search);
        if response.changed() && !history_changed {
            super::history::SearchHistoryUiOps::reset_navigation(search);
        }
        if !search.focus_requested {
            response.request_focus();
            search.focus_requested = true;
        }
        (response, history_changed)
    }

    fn should_refresh(
        search: &crate::app_state::SearchState,
        response: &egui::Response,
        history_changed: bool,
        ui: &egui::Ui,
        current_params: &(SearchParams, Option<std::path::PathBuf>),
    ) -> bool {
        (history_changed
            || response.changed()
            || response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
            || !search.md_search.query.is_empty()
                && search.md_last_params.as_ref() != Some(current_params))
            && search.md_last_params.as_ref() != Some(current_params)
    }

    fn render_history(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
    ) {
        if search.md_search.query.is_empty() && !search.md_history.recent_terms.is_empty() {
            ui.separator();
            crate::widgets::AlignCenter::new()
                .shrink_to_fit(true)
                .content(|ui| {
                    ui.label(
                        egui::RichText::new(
                            crate::i18n::I18nOps::get().search.recent_searches.clone(),
                        )
                        .strong(),
                    );
                    if ui
                        .button(crate::i18n::I18nOps::get().search.clear_history.clone())
                        .clicked()
                    {
                        search.md_history.clear();
                        super::history::SearchHistoryUiOps::reset_navigation(search);
                    }
                })
                .show(ui);
            Self::render_recent_terms(ui, search, workspace);
        }
    }

    fn render_recent_terms(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
    ) {
        let terms = search.md_history.recent_terms.clone();
        for action in super::history::SearchHistoryUiOps::render_recent_terms(ui, &terms) {
            match action {
                super::history::SearchHistoryAction::Select(term) => {
                    search.md_search.query = term;
                    super::history::SearchHistoryUiOps::reset_navigation(search);
                    let workspace_root = workspace.map(|workspace| workspace.root.clone());
                    let current_params = (search.md_search.clone(), workspace_root);
                    Self::refresh_results(search, workspace, current_params, true);
                }
                super::history::SearchHistoryAction::Remove(term) => {
                    search.md_history.remove_term(&term);
                    super::history::SearchHistoryUiOps::reset_navigation(search);
                }
            }
        }
    }

    fn render_results(
        ui: &mut egui::Ui,
        search: &crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        action: &mut AppAction,
    ) {
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if search.md_results.is_empty() && !search.md_search.query.is_empty() {
                    ui.label(crate::i18n::I18nOps::get().search.no_results.clone());
                } else {
                    let ws_root = workspace.map(|ws| ws.root.clone());
                    for result in &search.md_results {
                        md_tab_render::render_result(ui, result, ws_root.as_deref(), action);
                    }
                }
            });
    }

    fn refresh_results(
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        current_params: (SearchParams, Option<std::path::PathBuf>),
        remember: bool,
    ) {
        if search.md_search.query.is_empty() {
            search.md_last_params = Some(current_params);
            search.md_results.clear();
            return;
        }

        let Some(workspace) = workspace else {
            search.md_last_params = None;
            search.md_results.clear();
            return;
        };
        search.md_last_params = Some(current_params);
        search.md_results = Self::search_workspace(search, workspace);
        if remember {
            search
                .md_history
                .push_term(search.md_search.query.clone(), MD_SEARCH_HISTORY_LIMIT);
        }
    }

    fn search_workspace(
        search: &crate::app_state::SearchState,
        workspace: &katana_core::workspace::Workspace,
    ) -> Vec<katana_core::search::SearchResult> {
        katana_core::search::WorkspaceSearchOps::search_workspace(
            workspace,
            &search.md_search.query,
            search.md_search.match_case,
            search.md_search.match_word,
            search.md_search.use_regex,
            MD_SEARCH_LIMIT,
        )
    }
}
