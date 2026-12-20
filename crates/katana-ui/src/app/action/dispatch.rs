use crate::app::*;
use crate::app_state::*;
use crate::shell::*;

mod document;
mod panels;

impl KatanaApp {
    pub(super) fn dispatch_action(&mut self, ctx: &egui::Context, action: AppAction) {
        let selected_document =
            crate::app::preview::keyboard_focus::PageNavigationFocusOps::selection_path(&action);
        let opens_file = matches!(
            &action,
            AppAction::PickOpenFileInCurrentWorkspace | AppAction::PickOpenFileInNewWorkspace
        );
        let previous_active_path = self.state.active_path();
        if !self.action_available(&action) {
            return;
        }
        self.route_primary(ctx, action);
        crate::app::preview::keyboard_focus::PageNavigationFocusOps::finish_action(
            ctx,
            selected_document,
            opens_file,
            previous_active_path,
            self.state.active_path(),
            self.pending_workspace_file_open.as_deref(),
        );
    }

    fn action_available(&mut self, action: &AppAction) -> bool {
        use crate::views::panels::preview::{PreviewMenu, PreviewMenuAvailability};
        let menu = match action {
            AppAction::ShowMetaInfo(_) => PreviewMenu::Info,
            AppAction::ExportDocument(_) => PreviewMenu::Export,
            AppAction::RefreshDocument { .. } => PreviewMenu::Refresh,
            _ => return true,
        };
        PreviewMenuAvailability::for_app(self, menu)
    }

    fn route_primary(&mut self, ctx: &egui::Context, action: AppAction) {
        if let Some(action) = self
            .route_workspace_selection(action)
            .and_then(|action| self.route_filesystem_edit(action))
            .and_then(|action| self.route_document_selection(action))
            .and_then(|action| self.route_editor_change(ctx, action))
            .and_then(|action| self.route_document_status(ctx, action))
            .and_then(|action| self.route_panel_toggle(action))
            .and_then(|action| self.route_rail_popup(action))
            .and_then(|action| self.route_slideshow(ctx, action))
        {
            self.dispatch_secondary(ctx, action);
        }
    }

    fn handle_action_close_workspace(&mut self) {
        self.save_workspace_state();
        self.state.workspace.set_data(None);
        self.state.document.open_documents.clear();
        self.state.document.active_doc_idx = None;
        self.state.document.tab_groups.clear();
        self.state.document.tab_view_modes.clear();
        self.state.document.tab_split_states.clear();
        self.state.document.recently_closed_tabs.clear();
        self.state.layout.diff_review = None;
        self.state.search.clear_workspace_scoped_results();
        self.state.layout.status_message = Some((
            crate::i18n::I18nOps::get().status.closed_workspace.clone(),
            crate::app_state::StatusType::Success,
        ));
    }

    pub(crate) fn handle_pick_open_workspace_result(
        &mut self,
        result: crate::shell_ui::NativeDialogResult<std::path::PathBuf>,
    ) {
        match result {
            crate::shell_ui::NativeDialogResult::Picked(path) => self.handle_open_explorer(path),
            crate::shell_ui::NativeDialogResult::Cancelled => {}
            crate::shell_ui::NativeDialogResult::Unavailable => {
                self.pending_dialog_action = Some(AppAction::PickOpenWorkspace);
                self.file_dialog.pick_directory();
            }
        }
    }
}
