/* WHY: Isolated file system operation modals (Create/Rename/Delete) for clean state handling. */

use crate::shell::KatanaApp;
use eframe::egui;

impl KatanaApp {
    pub(crate) fn show_file_operations_modals(&mut self, ctx: &egui::Context) {
        self.show_create_node_dialog(ctx);
        self.show_rename_and_delete_dialog(ctx);
        self.show_move_node_dialog(ctx);
    }

    fn show_create_node_dialog(&mut self, ctx: &egui::Context) {
        if let Some(mut modal_data) = self.state.layout.create_fs_node_modal.take() {
            let visible_ext = crate::app::workspace::WorkspaceExtensionPolicy::file_creation(
                &self.state.config.settings.settings().workspace,
            );
            let close = crate::views::modals::file_ops::CreateFsNodeModal::new(
                &mut modal_data,
                &visible_ext,
                &mut self.pending_action,
            )
            .show(ctx);
            if !close {
                self.state.layout.create_fs_node_modal = Some(modal_data);
            }
        }
    }

    fn show_rename_and_delete_dialog(&mut self, ctx: &egui::Context) {
        if let Some(mut modal_data) = self.state.layout.rename_modal.take()
            && !crate::views::modals::file_ops::RenameModal::new(
                &mut modal_data,
                &mut self.pending_action,
            )
            .show(ctx)
        {
            self.state.layout.rename_modal = Some(modal_data);
        }
        if let Some(modal_data) = self.state.layout.delete_modal.take()
            && !crate::views::modals::file_ops::DeleteModal::new(
                &modal_data,
                &mut self.pending_action,
            )
            .show(ctx)
        {
            self.state.layout.delete_modal = Some(modal_data);
        }
    }

    fn show_move_node_dialog(&mut self, ctx: &egui::Context) {
        let ws_root = self
            .state
            .workspace
            .data
            .as_ref()
            .map(|workspace| workspace.root.clone());
        if let Some(modal_data) = self.state.layout.move_modal.take()
            && !crate::views::modals::file_ops::MoveModal::new(
                &modal_data,
                ws_root.as_deref(),
                &mut self.pending_action,
            )
            .show(ctx)
        {
            self.state.layout.move_modal = Some(modal_data);
        }
    }
}
