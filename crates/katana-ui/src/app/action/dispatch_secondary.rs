use crate::app::workspace::WorkspaceOps;
use crate::app_state::*;
use crate::shell::*;

mod navigation;
mod tools;

impl KatanaApp {
    pub(super) fn dispatch_secondary(&mut self, ctx: &egui::Context, action: AppAction) {
        if self.dispatch_preview_operation_action(ctx, &action) {
            return;
        }
        if let Some(action) = self
            .route_open_and_move(ctx, action)
            .and_then(|action| self.route_tab_order(action))
            .and_then(|action| self.route_help(action))
            .and_then(|action| self.route_authoring(action))
            .and_then(|action| self.route_application_lifecycle(ctx, action))
            .and_then(|action| self.route_document_tools(ctx, action))
            .and_then(|action| self.route_zoom_and_tabs(ctx, action))
        {
            self.dispatch_tertiary(ctx, action);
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
        let result =
            katana_core::update::UpdateInstallerOps::execute_relauncher_with_cleanup(prep, || {
                self.shutdown_document_previews()
            });
        if let Err(error) = result {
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
