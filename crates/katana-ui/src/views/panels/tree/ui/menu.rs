use super::super::types::*;
use crate::shell_ui::TreeRenderContext;
use eframe::egui;

impl<'a, 'b, 'c> TreeContextMenu<'a, 'b, 'c> {
    pub(super) fn show_common_menu(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        ctx: &mut TreeRenderContext<'_, '_>,
    ) {
        let msg = &crate::i18n::I18nOps::get().action;
        ui.separator();
        Self::show_path_actions(ui, path, ctx);
        ui.separator();
        if ui.button(msg.rename.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::RequestRename(path.to_path_buf());
            ui.close();
        }
        if ui.button(msg.delete.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::RequestDelete(path.to_path_buf());
            ui.close();
        }
    }

    fn show_path_actions(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        ctx: &mut TreeRenderContext<'_, '_>,
    ) {
        let msg = &crate::i18n::I18nOps::get().action;
        if ui.button(msg.reveal_in_os.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::RevealInOs(path.to_path_buf());
            ui.close();
        }
        if ui.button(msg.copy_path.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::CopyPathToClipboard(path.to_path_buf());
            ui.close();
        }
        if ui.button(msg.copy_relative_path.clone()).clicked() {
            *ctx.action =
                crate::app_state::AppAction::CopyRelativePathToClipboard(path.to_path_buf());
            ui.close();
        }
        if ui.button(msg.show_meta_info.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::ShowMetaInfo(path.to_path_buf());
            ui.close();
        }
    }
}
