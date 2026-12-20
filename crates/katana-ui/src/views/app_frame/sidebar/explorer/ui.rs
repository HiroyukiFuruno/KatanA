use crate::shell::KatanaApp;
use crate::views::app_frame::types::*;
use eframe::egui;

const EXPLORER_ANIM_SPEED: f32 = 0.15;

impl<'a> ExplorerSidebar<'a> {
    pub(crate) fn new(app: &'a mut KatanaApp) -> Self {
        Self { app }
    }

    pub(crate) fn show(self, ui: &mut egui::Ui) {
        let app = &mut *self.app;
        let rail_resp = Self::render_rail(ui, app);
        let hover_id = egui::Id::new("explorer_hover_open");
        if app.state.layout.show_explorer {
            Self::render_pinned_panel(ui, app);
            ui.ctx().data_mut(|data| data.insert_temp(hover_id, false));
            Self::render_rail_popup(ui, app);
            return;
        }
        Self::render_hover_panel(ui, app, rail_resp.response.rect, hover_id);
        Self::render_rail_popup(ui, app);
    }

    fn render_rail(ui: &mut egui::Ui, app: &mut KatanaApp) -> egui::InnerResponse<()> {
        egui::Panel::left("activity_rail")
            .resizable(false)
            .exact_size(
                crate::shell::SIDEBAR_COLLAPSED_TOGGLE_WIDTH + crate::shell::ACTIVITY_RAIL_PADDING,
            )
            .frame(
                egui::Frame::side_top_panel(&ui.ctx().global_style())
                    .inner_margin(egui::Margin::ZERO),
            )
            .show_inside(ui, |ui| Self::render_rail_contents(ui, app))
    }

    fn render_rail_contents(ui: &mut egui::Ui, app: &mut KatanaApp) {
        ui.vertical_centered(|ui| {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(crate::shell::ACTIVITY_RAIL_PADDING);
                ExplorerSidebarItems::render_settings_toggle(
                    ui,
                    app,
                    egui::Id::new("rail_fixed").with("settings"),
                );
                ui.add_space(crate::shell::ACTIVITY_RAIL_PADDING);
                ExplorerSidebarItems::render_history_toggle(
                    ui,
                    app,
                    egui::Id::new("rail_fixed").with("history"),
                    0,
                );
                ui.add_space(crate::shell::ACTIVITY_RAIL_PADDING);
                ExplorerSidebarItems::render_help_toggle(
                    ui,
                    app,
                    egui::Id::new("rail_fixed").with("help"),
                );
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.add_space(crate::shell::ACTIVITY_RAIL_PADDING);
                    Self::render_rail_items(ui, app);
                });
            });
        });
    }

    fn render_pinned_panel(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let response = egui::Panel::left("explorer_tree")
            .resizable(true)
            .min_size(crate::shell::FILE_TREE_PANEL_MIN_WIDTH)
            .default_size(crate::shell::FILE_TREE_PANEL_DEFAULT_WIDTH)
            .frame(crate::views::panels::explorer::ExplorerPanel::frame(
                &ui.ctx().global_style(),
            ))
            .show_inside(ui, |ui| Self::render_explorer_contents(ui, app));
        ui.painter().line_segment(
            [
                response.response.rect.right_top(),
                response.response.rect.right_bottom(),
            ],
            ui.visuals().window_stroke(),
        );
    }

    fn render_explorer_contents(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let active_path = super::active_explorer_path(
            app.state.document.active_document(),
            app.state
                .workspace
                .data
                .as_ref()
                .map(|workspace| workspace.root.as_path()),
        );
        let vertical_line = app
            .state
            .config
            .settings
            .settings()
            .layout
            .accordion_vertical_line;
        crate::views::panels::explorer::ExplorerPanel::new(
            &mut app.state.workspace,
            &mut app.state.search,
            &app.state.global_workspace.state().histories,
            active_path.as_deref(),
            &app.state.document.tab_groups,
            &mut app.pending_action,
            vertical_line,
        )
        .show(ui);
    }

    fn render_hover_panel(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        rail_rect: egui::Rect,
        hover_id: egui::Id,
    ) {
        let cooldown_id = egui::Id::new("explorer_hover_cooldown");
        let button_rect = ui
            .ctx()
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("explorer_btn_rect")));
        let open = ui
            .ctx()
            .data(|data| data.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let in_cooldown = ui
            .ctx()
            .data(|data| data.get_temp(cooldown_id).unwrap_or(false));
        let over_button = Self::pointer_over_button(ui, button_rect);
        Self::update_cooldown(ui, cooldown_id, in_cooldown, over_button);
        if !open && !in_cooldown && over_button {
            ui.ctx().data_mut(|data| data.insert_temp(hover_id, true));
        }
        let anim = ui.ctx().animate_bool_with_time(
            egui::Id::new("explorer_hover_anim"),
            open,
            EXPLORER_ANIM_SPEED,
        );
        if anim > 0.0 {
            super::hover::ExplorerHoverOverlay::show(ui, app, anim, rail_rect, button_rect);
        }
    }

    fn pointer_over_button(ui: &egui::Ui, button_rect: Option<egui::Rect>) -> bool {
        ui.input(|input| input.pointer.hover_pos())
            .is_some_and(|pos| {
                button_rect.is_some_and(|rect| {
                    rect.expand(super::hover::EXPLORER_HOVER_MARGIN)
                        .contains(pos)
                })
            })
    }

    fn update_cooldown(ui: &egui::Ui, id: egui::Id, in_cooldown: bool, over_button: bool) {
        if in_cooldown && !over_button {
            ui.ctx().data_mut(|data| data.insert_temp(id, false));
        }
    }
}
