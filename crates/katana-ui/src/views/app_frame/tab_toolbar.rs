use super::types::*;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use crate::shell_logic::ShellLogicOps;
use eframe::egui;

/* WHY: Fixed height for Row 2 (breadcrumbs + meta) and Row 3 (controls). */
const TOOLBAR_ROW_HEIGHT: f32 = 28.0;
const BREADCRUMB_LEFT_PADDING: f32 = 8.0;

impl<'a> TabToolbar<'a> {
    pub(crate) fn new(app: &'a mut KatanaApp) -> Self {
        Self { app }
    }

    pub(crate) fn show(self, ui: &mut egui::Ui) {
        let app = self.app;
        ui.vertical(|ui| {
            Self::render_tab_rows(ui, app);
            if let Some((doc_path, is_virtual, linter_rule_id)) = Self::document_info(app) {
                Self::render_document_toolbar(ui, app, doc_path, is_virtual, linter_rule_id);
            }
        });
    }

    fn render_tab_rows(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let ws_root = app
            .state
            .workspace
            .data
            .as_ref()
            .map(|ws| ws.root.as_path());
        let tab_action = crate::views::top_bar::TabBar {
            workspace_root: ws_root,
            open_documents: &app.state.document.open_documents,
            active_doc_idx: app.state.document.active_doc_idx,
            recently_closed_tabs: &app.state.document.recently_closed_tabs,
            tab_groups: &app.state.document.tab_groups,
            inline_rename_group: &app.state.layout.inline_rename_group,
            show_dirty_indicator: Self::show_dirty_indicator(app),
            scroll_to_active_tab: &mut app.state.document.scroll_to_active_tab,
        }
        .show(ui);
        if let Some(action) = tab_action {
            app.pending_action = action;
        }
        if let Some(action) =
            crate::views::top_bar::url_source::UrlSourceBar::show(ui, &mut app.state.url_tab)
        {
            app.pending_action = action;
        }
    }

    fn document_info(app: &KatanaApp) -> Option<(std::path::PathBuf, bool, Option<String>)> {
        app.state.active_document().map(|doc| {
            let path_string = doc.path.to_string_lossy();
            let is_virtual = path_string.starts_with("Katana://ChangeLog")
                || path_string.starts_with("Katana://Welcome")
                || path_string.starts_with("Katana://Guide")
                || crate::app::LintFixReviewPath::is_review_path(&doc.path);
            let linter_rule_id =
                crate::linter_docs::LinterDocIdentity::from_virtual_path(&doc.path)
                    .map(|identity| identity.rule_id().to_string());
            (doc.path.clone(), is_virtual, linter_rule_id)
        })
    }

    fn render_document_toolbar(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        doc_path: std::path::PathBuf,
        is_virtual: bool,
        _linter_rule_id: Option<String>,
    ) {
        let mut out_action = None;

        Self::render_breadcrumb_row(ui, app, &doc_path, is_virtual, &mut out_action);
        if app.state.search.doc_search_open
            && let Some(action) =
                crate::views::top_bar::search::DocSearchBar::show(ui, &mut app.state.search)
        {
            out_action = Some(action);
        }
        if let Some(action) = out_action {
            app.pending_action = action;
        }
    }

    fn render_breadcrumb_row(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        doc_path: &std::path::Path,
        is_virtual: bool,
        out_action: &mut Option<AppAction>,
    ) {
        let available_width = ui.available_width();
        ui.allocate_ui_with_layout(
            egui::vec2(available_width, TOOLBAR_ROW_HEIGHT),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                /* WHY: FB25 — GitHub button moved to preview pane (content.rs). */

                /* WHY: Inner left_to_right fills remaining width with breadcrumbs. */
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if is_virtual {
                        return;
                    }
                    ui.add_space(BREADCRUMB_LEFT_PADDING);
                    if let Some(a) = Self::render_breadcrumbs(ui, app, doc_path) {
                        *out_action = Some(a);
                    }
                });
            },
        );
    }

    fn render_breadcrumbs(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        doc_path: &std::path::Path,
    ) -> Option<AppAction> {
        let ws_root = app.state.workspace.data.as_ref().map(|ws| ws.root.clone());
        let rel = ShellLogicOps::relative_full_path(doc_path, ws_root.as_deref());
        Breadcrumbs::new(app, &rel, ws_root.as_deref()).show(ui)
    }

    fn show_dirty_indicator(app: &KatanaApp) -> bool {
        let behavior = &app.state.config.settings.settings().behavior;
        !behavior.auto_save || behavior.auto_save_interval_secs != 0.0
    }
}
