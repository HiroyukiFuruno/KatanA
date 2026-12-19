use crate::app::*;
use crate::app_state::*;
use crate::shell::*;

mod groups;
mod prompts;

impl KatanaApp {
    pub(super) fn dispatch_tertiary(&mut self, ctx: &egui::Context, action: AppAction) {
        let _ = self
            .route_terms(ctx, action)
            .and_then(|action| self.route_update_prompt(ctx, action))
            .and_then(|action| self.route_document_info(ctx, action))
            .and_then(|action| self.route_filesystem_prompt(action))
            .and_then(|action| self.route_path_tools(ctx, action))
            .and_then(|action| self.route_group_members(action))
            .and_then(|action| self.route_group_rename(ctx, action))
            .and_then(|action| self.route_group_appearance(action));
    }
}
