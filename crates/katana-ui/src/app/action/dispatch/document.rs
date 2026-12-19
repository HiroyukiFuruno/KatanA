use super::*;

impl KatanaApp {
    pub(super) fn route_workspace_selection(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::PickOpenWorkspace => {
                if crate::shell_ui::ShellUiOps::is_headless() {
                    self.pending_dialog_action = Some(AppAction::PickOpenWorkspace);
                    self.file_dialog.pick_directory();
                } else {
                    self.handle_pick_open_workspace_result(
                        crate::shell_ui::ShellUiOps::open_folder_dialog_result(),
                    );
                }
            }
            AppAction::OpenWorkspace(p) => self.handle_open_explorer(p),
            AppAction::SelectWorkspaceTab(p) => self.handle_select_workspace_tab(p),
            AppAction::CloseWorkspaceTab(p) => self.handle_close_workspace_tab(p),
            AppAction::RefreshExplorer => self.handle_refresh_explorer(),
            AppAction::RemoveWorkspace(path) => self.handle_remove_explorer(path),
            AppAction::RemoveWorkspaceHistory(path) => self.handle_remove_workspace_history(path),
            AppAction::CloseWorkspace => self.handle_action_close_workspace(),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_filesystem_edit(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::CreateFsNode {
                parent_dir,
                is_dir,
                target_path,
            } => self.handle_action_create_fs_node(parent_dir, is_dir, target_path),
            AppAction::RenameFsNode {
                target_path,
                new_path,
            } => self.handle_action_rename_fs_node(target_path, new_path),
            AppAction::DeleteFsNode { target_path } => {
                self.handle_action_delete_fs_node(target_path)
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_document_selection(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::SelectDocument(p) => self.handle_action_select_document(p),
            AppAction::SelectDocumentAndJump {
                path,
                line,
                byte_range: _,
            } => self.handle_action_select_and_jump(path, line),
            AppAction::OpenMultipleDocuments(paths) => self.handle_action_open_multiple(paths),
            AppAction::CloseDocument(idx) => self.handle_action_close_document(idx),
            AppAction::CloseActiveDocument => {
                if let Some(idx) = self.state.document.active_doc_idx {
                    self.handle_action_close_document(idx);
                }
            }
            AppAction::ForceCloseDocument(idx) => {
                self.state.layout.pending_close_confirm = None;
                self.force_close_document(idx);
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_editor_change(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::UpdateBuffer(c) => self.handle_update_buffer(c),
            AppAction::ReplaceText { span, replacement } => {
                self.handle_replace_text(ctx, span, replacement)
            }
            AppAction::ApplyLintFixes(fixes) => self.handle_apply_lint_fixes(ctx, fixes),
            AppAction::ApplyLintFixesForFiles(batches) => {
                self.handle_apply_lint_fixes_for_files(ctx, batches)
            }
            AppAction::ConfirmCurrentDiffReviewFile => {
                self.handle_confirm_current_diff_review_file(ctx)
            }
            AppAction::RejectCurrentDiffReviewFile => self.handle_reject_current_diff_review_file(),
            AppAction::RejectAllDiffReviewFiles => {
                self.handle_reject_all_diff_review_files(ctx);
            }
            AppAction::ToggleTaskList {
                global_index,
                new_state,
            } => self.handle_toggle_task_list(global_index, new_state),
            AppAction::SaveDocument => self.handle_save_document(),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_document_status(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::ShowStatusMessage(msg, status_type) => {
                self.state.layout.status_message = Some((msg, status_type))
            }
            AppAction::RefreshDiagrams => self.handle_action_refresh_diagrams(ctx),
            AppAction::ChangeLanguage(lang) => self.handle_action_change_language(lang),
            AppAction::RefreshDocument { is_manual } => {
                self.handle_action_refresh_document(ctx, is_manual)
            }
            other => return Some(other),
        }
        None
    }
}
