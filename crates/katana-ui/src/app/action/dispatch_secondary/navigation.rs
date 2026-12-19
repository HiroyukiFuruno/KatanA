use super::*;

impl KatanaApp {
    pub(super) fn route_open_and_move(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::PickOpenFileInCurrentWorkspace | AppAction::PickOpenFileInNewWorkspace => {
                self.handle_action_pick_open_file(ctx, action);
            }
            AppAction::OpenFileInCurrentWorkspace(p) => {
                crate::app::action::FileOpenOps::open_in_current_workspace(self, p);
            }
            AppAction::OpenFileInNewWorkspace(p) => {
                crate::app::action::FileOpenOps::open_as_temporary_workspace(self, p);
            }
            AppAction::OpenDroppedFiles(paths) => {
                crate::app::action::FileOpenOps::open_dropped_files(self, paths);
            }
            AppAction::OpenUrl(url) => self.handle_open_url(ctx, url),
            AppAction::RequestMoveFsNode {
                source_path,
                target_dir,
            } => self.handle_action_request_move_fs_node(source_path, target_dir),
            AppAction::MoveFsNode {
                source_path,
                target_path,
            } => self.handle_action_move_fs_node(source_path, target_path),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_tab_order(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::CloseOtherDocuments(idx) => self.handle_action_close_other_documents(idx),
            AppAction::CloseAllDocuments => self.handle_action_close_all_documents(),
            AppAction::CloseDocumentsToRight(idx) => self.handle_action_close_to_right(idx),
            AppAction::CloseDocumentsToLeft(idx) => self.handle_action_close_to_left(idx),
            AppAction::TogglePinDocument(idx) => self.handle_action_toggle_pin(idx),
            AppAction::RestoreClosedDocument => self.handle_action_restore_closed_document(),
            AppAction::ReorderDocument {
                from,
                to,
                new_group_id,
            } => self.handle_action_reorder_document(from, to, new_group_id),
            AppAction::ReorderActivityRail { from, to } => {
                self.handle_action_reorder_activity_rail(from, to)
            }
            AppAction::ReorderWorkspaceTab { from, to } => {
                self.handle_reorder_workspace_tab(from, to)
            }
            other => return Some(other),
        }
        None
    }
}
