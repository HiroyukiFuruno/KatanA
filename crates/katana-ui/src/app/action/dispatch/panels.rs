use super::*;

impl KatanaApp {
    pub(super) fn route_panel_toggle(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::ToggleSettings => self.state.layout.show_settings ^= true,
            AppAction::ToggleExportPanel => self.handle_toggle_panel("export"),
            AppAction::ToggleStoryPanel => self.handle_toggle_panel("story"),
            AppAction::ToggleToolsPanel => self.handle_toggle_panel("tools"),
            AppAction::ToggleAbout => self.presentation.show_about = !self.presentation.show_about,
            AppAction::ToggleToc => self.handle_toggle_panel("toc"),
            AppAction::ToggleWorkspacePanel => self.handle_toggle_reload_panel("workspace"),
            AppAction::ToggleExplorer => self.handle_toggle_reload_panel("explorer"),
            AppAction::ToggleHistoryPanel => self.handle_toggle_reload_panel("history"),
            AppAction::ToggleSearchModal => self.state.layout.show_search_modal ^= true,
            AppAction::ToggleCommandPalette => self.state.command_palette.toggle(),
            AppAction::ToggleKatanaCommandPalette => {
                self.state.command_palette.toggle();
                if self.state.command_palette.is_open {
                    self.state.command_palette.current_query = ">".to_string();
                }
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_rail_popup(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::ToggleRailPopup(popup) => {
                if self.state.layout.active_rail_popup == Some(popup) {
                    self.state.layout.active_rail_popup = None;
                } else {
                    self.state.layout.active_rail_popup = Some(popup);
                    /* WHY: Ensure the sidebar explorer remains visible when a rail panel opens. */
                    self.state.layout.show_explorer = true;
                }
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_slideshow(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::ToggleSlideshow => self.handle_action_toggle_slideshow(ctx),
            AppAction::ToggleSlideshowHoverHighlight => {
                if crate::views::panels::preview::PreviewMenuAvailability::for_app(
                    self,
                    crate::views::panels::preview::PreviewMenu::Story,
                ) {
                    self.state.layout.slideshow_hover_highlight ^= true;
                }
            }
            AppAction::ToggleSlideshowShowDiagramControls => {
                if crate::views::panels::preview::PreviewMenuAvailability::for_app(
                    self,
                    crate::views::panels::preview::PreviewMenu::Story,
                ) {
                    self.state.layout.slideshow_show_diagram_controls ^= true;
                }
            }
            other => return Some(other),
        }
        None
    }
}
