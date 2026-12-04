use crate::app::workspace::WorkspaceOps;
use crate::app_state::*;
use crate::shell::*;

impl KatanaApp {
    pub(super) fn dispatch_secondary(&mut self, ctx: &egui::Context, action: AppAction) {
        if self.dispatch_preview_operation_action(ctx, &action) {
            return;
        }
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
            AppAction::OpenHelpDemo => self.handle_action_open_help_demo(),
            AppAction::OpenWelcomeScreen => self.handle_action_open_welcome_screen(),
            AppAction::OpenUserGuide => self.handle_action_open_user_guide(),
            AppAction::OpenGitHub => {
                let _ = open::that(crate::about_info::APP_REPOSITORY);
            }
            AppAction::OpenOfficialWebsite => {
                let _ = open::that(crate::about_info::APP_WEBSITE_URL);
            }
            AppAction::SwitchDemoLanguage(lang) => self.handle_action_switch_demo_lang(&lang),
            /* WHY: Markdown authoring — transform buffer around cursor / selection. */
            AppAction::AuthorMarkdown(op) => self.handle_action_author_markdown(op),
            /* WHY: Image ingest — implemented in Task 2 (stubs for now). */
            AppAction::IngestImageFile => self.handle_action_ingest_image_file(),
            AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),
            AppAction::Quit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            AppAction::None => {}
            AppAction::StartUpdateDownload => self.handle_action_install_update(),
            AppAction::InstallUpdate => self.handle_action_install_update(),
            AppAction::InstallUpdateAndRestart => {
                self.handle_update_relaunch(ctx);
            }
            AppAction::DocSearchQueryChanged => self.handle_action_doc_search_changed(),
            AppAction::DocSearchNext => self.handle_action_doc_search_next(ctx),
            AppAction::DocSearchPrev => self.handle_action_doc_search_prev(ctx),
            AppAction::ToggleProblemsPanel => self.state.diagnostics.is_panel_open ^= true,
            AppAction::RefreshDiagnostics => self.handle_action_refresh_diagnostics(),
            AppAction::FormatMarkdownFile(path) => {
                self.handle_action_format_markdown_file(ctx, path)
            }
            AppAction::FormatWorkspaceMarkdown(root) => {
                self.handle_action_format_workspace_markdown(ctx, root)
            }
            AppAction::ToggleExplorerFilter => {
                let current = self.state.search.filter_enabled;
                self.state.search.filter_enabled = !current;
                if !current {
                    ctx.memory_mut(|m| {
                        m.data
                            .insert_temp(egui::Id::new("filter_newly_enabled"), true)
                    });
                }
            }
            AppAction::SelectNextTab => self.handle_action_next_tab(),
            AppAction::SelectPrevTab => self.handle_action_prev_tab(),
            AppAction::ZoomIn => {
                const ZOOM_STEP: f32 = 0.1;
                let current = ctx.zoom_factor();
                ctx.set_zoom_factor(current + ZOOM_STEP);
            }
            AppAction::ZoomOut => {
                const ZOOM_STEP: f32 = 0.1;
                const ZOOM_MIN: f32 = 0.2;
                let current = ctx.zoom_factor();
                if current > ZOOM_MIN {
                    ctx.set_zoom_factor(current - ZOOM_STEP);
                }
            }
            _ => self.dispatch_tertiary(ctx, action),
        }
    }

    pub(super) fn handle_update_relaunch(&mut self, ctx: &egui::Context) {
        if self.pending_relaunch.is_none() {
            return;
        }
        if let Err(error) = self.flush_pending_persistence_before_relaunch() {
            tracing::error!(%error, "Failed to flush pending persistence before update relaunch");
            self.state.update.phase = None;
            self.state.update.checking = false;
            self.state.update.install_error =
                Some(katana_core::update::CheckUpdateError::from_preparation_error(error));
            self.show_update_dialog = true;
            ctx.request_repaint();
            return;
        }
        let Some(prep) = self.pending_relaunch.take() else {
            return;
        };
        if let Err(error) = katana_core::update::UpdateInstallerOps::execute_relauncher(prep) {
            tracing::warn!(%error, "update relaunch helper failed to start");
            self.state.update.phase = None;
            self.state.update.checking = false;
            self.state.update.install_error =
                Some(katana_core::update::CheckUpdateError::from_preparation_error(error));
            self.show_update_dialog = true;
            ctx.request_repaint();
        }
    }

    fn flush_pending_persistence_before_relaunch(&mut self) -> anyhow::Result<()> {
        self.save_workspace_state();
        let mut errors = Vec::new();
        if let Err(error) = self.state.config.settings.flush_pending() {
            errors.push(format!("settings: {error}"));
        }
        if let Err(error) = self.state.global_workspace.flush_pending() {
            errors.push(format!("workspace: {error}"));
        }
        if !self.state.config.settings.settings_save_succeeded() {
            errors.push("settings: save request was not accepted or did not complete".to_string());
        }
        if !self.state.config.settings.workspace_save_succeeded() {
            errors.push(
                "workspace state: save request was not accepted or did not complete".to_string(),
            );
        }
        if !self.state.global_workspace.save_succeeded() {
            errors.push(
                "global workspace: save request was not accepted or did not complete".to_string(),
            );
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(anyhow::anyhow!(errors.join("; ")))
        }
    }
}

#[cfg(test)]
#[path = "dispatch_secondary_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "dispatch_update_tests.rs"]
mod update_tests;
