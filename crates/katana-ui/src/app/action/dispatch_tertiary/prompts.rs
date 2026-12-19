use super::*;

impl KatanaApp {
    pub(super) fn route_terms(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::AcceptTerms(version) => {
                self.state
                    .config
                    .settings
                    .settings_mut()
                    .terms_accepted_version = Some(version);
                if !self.state.config.try_save_settings() {
                    tracing::warn!("Failed to save terms acceptance");
                }
            }
            AppAction::DeclineTerms => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_update_prompt(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::CheckForUpdates => self.start_update_check(true),
            AppAction::SkipVersion(version) => {
                self.state
                    .config
                    .settings
                    .settings_mut()
                    .updates
                    .skipped_version = Some(version);
                let _ = self.state.config.try_save_settings();
                self.show_update_dialog = false;
            }
            AppAction::DismissUpdate => self.show_update_dialog = false,
            AppAction::ConfirmRelaunch => {
                self.handle_update_relaunch(ctx);
            }
            AppAction::ShowReleaseNotes => self.handle_show_release_notes(),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_document_info(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::ExportDocument(fmt) => self.handle_export_document(ctx, fmt),
            AppAction::ShowMetaInfo(path) => self.presentation.show_meta_info_for = Some(path),
            AppAction::ClearAllCaches => self.handle_action_clear_all_caches(ctx),
            AppAction::OpenLinterDoc(rule_id, docs_url) => {
                self.handle_open_linter_doc(ctx, rule_id, docs_url);
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_filesystem_prompt(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::RequestNewFile(path) => {
                let extensions = crate::app::workspace::WorkspaceExtensionPolicy::file_creation(
                    &self.state.config.settings.settings().workspace,
                );
                let ext = extensions.first().cloned();
                self.state.layout.create_fs_node_modal = Some((path, String::new(), ext, false));
            }
            AppAction::RequestNewDirectory(path) => {
                self.state.layout.create_fs_node_modal = Some((path, String::new(), None, true));
            }
            AppAction::RequestRename(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.state.layout.rename_modal = Some((path, name));
            }
            AppAction::RequestDelete(path) => self.state.layout.delete_modal = Some(path),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_path_tools(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::CopyPathToClipboard(path) => {
                ctx.copy_text(path.to_string_lossy().to_string());
            }
            AppAction::CopyRelativePathToClipboard(path) => {
                let rel_path = if let Some(ws) = &self.state.workspace.data {
                    path.strip_prefix(&ws.root).unwrap_or(&path).to_path_buf()
                } else {
                    path.clone()
                };
                ctx.copy_text(rel_path.to_string_lossy().to_string());
            }
            AppAction::RevealInOs(path) => self.handle_action_reveal_in_os(path),
            other => return Some(other),
        }
        None
    }
}
