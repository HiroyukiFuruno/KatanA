/* WHY: Encapsulated filename search tab rendering logic to manage UI complexity and maintain modularity. */

use crate::app_state::AppAction;
use eframe::egui;

pub struct FilenameTabOps;

impl FilenameTabOps {
    pub(crate) fn show_filename_tab(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        action: &mut AppAction,
    ) {
        let (include_regexes, exclude_regexes) = Self::render_search_fields(ui, search);
        Self::refresh_results(search, workspace, &include_regexes, &exclude_regexes);
        Self::render_results(ui, search, workspace, action);
    }

    fn render_search_fields(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
    ) -> (Vec<regex::Regex>, Vec<regex::Regex>) {
        Self::render_query_bar(ui, search);
        let (include_regexes, include_valid) = Self::build_patterns(&search.include_pattern);
        let (exclude_regexes, exclude_valid) = Self::build_patterns(&search.exclude_pattern);
        Self::render_pattern_bars(ui, search, include_valid, exclude_valid);
        (include_regexes, exclude_regexes)
    }

    fn render_query_bar(ui: &mut egui::Ui, search: &mut crate::app_state::SearchState) {
        let response = crate::widgets::SearchBar::new(&mut search.file_search)
            .hint_text(crate::i18n::I18nOps::get().search.query_hint.clone())
            .id_source("search_tabs_file_name_bar")
            .show(ui);
        if !search.focus_requested {
            response.request_focus();
            search.focus_requested = true;
        }
    }

    fn build_patterns(pattern: &str) -> (Vec<regex::Regex>, bool) {
        super::utils::SearchUtilsOps::build_regexes(pattern)
    }

    fn render_pattern_bars(
        ui: &mut egui::Ui,
        search: &mut crate::app_state::SearchState,
        include_valid: bool,
        exclude_valid: bool,
    ) {
        Self::render_pattern_bar(
            ui,
            &mut search.include_pattern,
            include_valid,
            "search_tabs_include_bar",
            crate::i18n::I18nOps::get()
                .search
                .include_pattern_hint
                .clone(),
        );
        Self::render_pattern_bar(
            ui,
            &mut search.exclude_pattern,
            exclude_valid,
            "search_tabs_exclude_bar",
            crate::i18n::I18nOps::get()
                .search
                .exclude_pattern_hint
                .clone(),
        );
    }

    fn render_pattern_bar(
        ui: &mut egui::Ui,
        pattern: &mut String,
        valid: bool,
        id: &'static str,
        hint: String,
    ) {
        let err_color = super::utils::SearchUtilsOps::get_error_color(ui);
        let color = if valid {
            ui.visuals().text_color()
        } else {
            err_color
        };
        crate::widgets::SearchBar::simple(pattern)
            .hint_text(hint)
            .id_source(id)
            .text_color(color)
            .show(ui);
    }

    fn refresh_results(
        search: &mut crate::app_state::SearchState,
        workspace: Option<&katana_core::workspace::Workspace>,
        include_regexes: &[regex::Regex],
        exclude_regexes: &[regex::Regex],
    ) {
        let current_params = (
            search.file_search.clone(),
            search.include_pattern.clone(),
            search.exclude_pattern.clone(),
            workspace.map(|ws| ws.root.clone()),
        );
        if search.last_params.as_ref() != Some(&current_params) {
            search.last_params = Some(current_params);
            let query = search.file_search.query.clone();
            if query.is_empty() && include_regexes.is_empty() && exclude_regexes.is_empty() {
                search.results.clear();
            } else if let Some(ws) = workspace {
                search.results =
                    Self::collect_results(search, ws, &query, include_regexes, exclude_regexes);
            }
        }
    }

    fn collect_results(
        search: &crate::app_state::SearchState,
        workspace: &katana_core::workspace::Workspace,
        query: &str,
        include_regexes: &[regex::Regex],
        exclude_regexes: &[regex::Regex],
    ) -> Vec<std::path::PathBuf> {
        let mut results = Vec::new();
        crate::shell_logic::ShellLogicOps::collect_matches(
            &workspace.tree,
            query,
            include_regexes,
            exclude_regexes,
            &workspace.root,
            search.file_search.match_case,
            search.file_search.match_word,
            search.file_search.use_regex,
            &mut results,
        );
        results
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
                if search.results.is_empty() && !search.file_search.query.is_empty() {
                    ui.label(crate::i18n::I18nOps::get().search.no_results.clone());
                } else {
                    let ws_root = workspace.map(|ws| ws.root.clone());
                    for path in &search.results {
                        Self::render_result(ui, path, ws_root.as_deref(), action);
                    }
                }
            });
    }

    fn render_result(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        workspace_root: Option<&std::path::Path>,
        action: &mut AppAction,
    ) {
        let rel = crate::shell_logic::ShellLogicOps::relative_full_path(path, workspace_root);
        if ui
            .add(egui::Button::selectable(false, rel).frame_when_inactive(true))
            .clicked()
            && path.exists()
        {
            *action = AppAction::SelectDocument(path.to_path_buf());
        }
    }
}
