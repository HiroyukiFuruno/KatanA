use crate::shell::KatanaApp;
use crate::views::app_frame::types::*;
use eframe::egui;

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;

/* WHY: Collection of static sidebar item rendering functions. */
impl ExplorerSidebarItems {
    pub(super) fn render_selected_toggle(
        ui: &mut egui::Ui,
        icon: crate::Icon,
        selected: bool,
        interact_id: egui::Id,
        widget_info: egui::WidgetInfo,
        tooltip: String,
    ) -> egui::Response {
        let resp = ui.add(
            icon.selected_button(ui, crate::icon::IconSize::Large, selected)
                .sense(egui::Sense::hover()),
        );
        resp.widget_info(|| widget_info.clone());
        ui.interact(resp.rect, interact_id, egui::Sense::click_and_drag())
            .on_hover_text(tooltip)
    }

    fn render_explorer_context_menu(ui: &mut egui::Ui, app: &mut KatanaApp) {
        if ui
            .button(crate::i18n::I18nOps::get().menu.open_workspace.clone())
            .clicked()
        {
            app.pending_action = crate::shell_ui::ShellUiOps::pick_open_workspace();
            ui.close();
        }
        if ui
            .button(crate::i18n::I18nOps::get().action.open_file.clone())
            .clicked()
        {
            app.pending_action = crate::app_state::AppAction::PickOpenFileInCurrentWorkspace;
            ui.close();
        }
        if app.state.workspace.data.is_some() {
            ui.separator();
            if ui
                .button(crate::i18n::I18nOps::get().menu.close_workspace.clone())
                .clicked()
            {
                app.pending_action = crate::app_state::AppAction::CloseWorkspace;
                ui.close();
            }
        }
    }

    /* WHY: Renders the "Add Workspace" button with i18n tooltip and picker action. */
    pub(crate) fn render_add_workspace(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        interact_id: egui::Id,
    ) -> Option<egui::Response> {
        let resp = ui.add(
            crate::Icon::Plus
                .button(ui, crate::icon::IconSize::Large)
                .sense(egui::Sense::hover()),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                crate::i18n::I18nOps::get()
                    .workspace
                    .open_workspace_button
                    .clone(),
            )
        });
        let interact_resp = ui
            .interact(resp.rect, interact_id, egui::Sense::click_and_drag())
            .on_hover_text(
                crate::i18n::I18nOps::get()
                    .workspace
                    .open_workspace_button
                    .clone(),
            );
        if interact_resp.clicked() {
            app.pending_action = crate::shell_ui::ShellUiOps::pick_open_workspace();
        }
        Some(interact_resp)
    }

    /* WHY: Renders the workspace panel visibility toggle button. */
    pub(crate) fn render_workspace_toggle(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        interact_id: egui::Id,
    ) -> Option<egui::Response> {
        let tooltip = crate::i18n::I18nOps::get()
            .workspace
            .sidebar_workspace_tooltip
            .clone();
        let interact_resp = Self::render_selected_toggle(
            ui,
            crate::Icon::FolderOpen,
            app.state.layout.show_workspace_panel,
            interact_id,
            egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip.clone()),
            tooltip,
        );
        app.state.layout.workspace_toggle_y = interact_resp.rect.top();
        if interact_resp.clicked() {
            app.pending_action = crate::app_state::AppAction::ToggleWorkspacePanel;
        }
        Some(interact_resp)
    }

    /* WHY: Renders the file explorer panel toggle with context menu support. */
    pub(crate) fn render_explorer_toggle(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        interact_id: egui::Id,
    ) -> Option<egui::Response> {
        let tooltip = crate::i18n::I18nOps::get().workspace.explorer_title.clone();
        let interact_resp = Self::render_selected_toggle(
            ui,
            crate::Icon::Explorer,
            app.state.layout.show_explorer,
            interact_id,
            egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip.clone()),
            tooltip,
        );

        interact_resp.context_menu(|ui| Self::render_explorer_context_menu(ui, app));

        if interact_resp.clicked() {
            app.pending_action = crate::app_state::AppAction::ToggleExplorer;
            /* WHY: Set cooldown so hover does not re-open immediately when the cursor
             * stays on the button after a click (covers both pin and unpin). */
            interact_resp
                .ctx
                .data_mut(|d| d.insert_temp(egui::Id::new("explorer_hover_cooldown"), true));
        }
        Some(interact_resp)
    }

    /* WHY: Renders the sidebar search toggle button targeting the foreground popup. */
    pub(crate) fn render_search_toggle(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        interact_id: egui::Id,
    ) -> Option<egui::Response> {
        let widget_label = crate::i18n::I18nOps::get().help.shortcut_search.clone();
        let tooltip = crate::i18n::I18nOps::get().search.modal_title.clone();
        let enabled = ui.is_enabled();
        let interact_resp = Self::render_selected_toggle(
            ui,
            crate::Icon::Search,
            app.state.layout.show_search_modal,
            interact_id,
            egui::WidgetInfo::labeled(egui::Role::Image, enabled, widget_label),
            tooltip,
        );
        interact_resp.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                enabled,
                crate::i18n::I18nOps::get().search.modal_title.clone(),
            )
        });
        if interact_resp.clicked() {
            app.pending_action = crate::app_state::AppAction::ToggleSearchModal;
            app.state.layout.active_rail_popup = None;
        }
        Some(interact_resp)
    }
}
