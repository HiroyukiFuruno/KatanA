use super::*;

impl KatanaApp {
    pub(super) fn route_group_members(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::CreateTabGroup {
                name,
                color_hex,
                initial_member,
            } => self.handle_action_create_tab_group(name, color_hex, vec![initial_member]),
            AppAction::CreateTabGroupMany {
                name,
                color_hex,
                members,
            } => self.handle_action_create_tab_group(name, color_hex, members),
            AppAction::AddTabToGroup { group_id, member } => {
                self.handle_action_add_tabs_to_group(group_id, vec![member])
            }
            AppAction::AddTabsToGroup { group_id, members } => {
                self.handle_action_add_tabs_to_group(group_id, members)
            }
            AppAction::RemoveTabFromGroup(member) => {
                self.handle_action_remove_tab_from_group(member)
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_group_rename(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::RenameTabGroup { group_id, new_name } => {
                self.handle_action_rename_tab_group(group_id, new_name)
            }
            AppAction::FinishInlineRename {
                group_id,
                new_identity,
            } => {
                let accepted = new_identity.is_none_or(|(name, color)| {
                    self.update_tab_group_identity(&group_id, name, color)
                });
                if accepted {
                    egui::Popup::close_id(ctx, egui::Id::new("group_popup").with(&group_id));
                    if self.state.layout.inline_rename_group.as_deref() == Some(&group_id) {
                        self.state.layout.inline_rename_group = None;
                    }
                }
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_group_appearance(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::RecolorTabGroup {
                group_id,
                new_color,
            } => self.handle_action_recolor_tab_group(group_id, new_color),
            AppAction::CloseTabGroup(group_id) => self.handle_action_close_tab_group(group_id),
            AppAction::UngroupTabGroup(group_id) => {
                if self.state.layout.inline_rename_group.as_deref() == Some(&group_id) {
                    self.state.layout.inline_rename_group = None;
                }
                self.state.document.tab_groups.retain(|g| g.id != group_id);
                self.save_workspace_state();
            }
            AppAction::ToggleCollapseTabGroup(group_id) => {
                self.handle_action_toggle_collapse_tab_group(group_id)
            }
            other => return Some(other),
        }
        None
    }
}
