use crate::shell::KatanaApp;
use eframe::egui;

pub(super) const EXPLORER_HOVER_MARGIN: f32 = 8.0;
const HOVER_PANEL_GAP: f32 = 2.0;
const HOVER_SHADOW_ALPHA: f32 = 48.0;
const HOVER_PANEL_ROUNDING: u8 = 8;

pub(super) struct ExplorerHoverOverlay;

impl ExplorerHoverOverlay {
    pub(super) fn show(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        anim: f32,
        rail_rect: egui::Rect,
        explorer_btn_rect: Option<egui::Rect>,
    ) {
        let panel_rect = Self::panel_rect(anim, rail_rect);
        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "explorer_hover_overlay_input_blocker",
            panel_rect,
        );
        let area_resp = Self::render_panel(ui, app, anim, rail_rect, panel_rect);
        Self::update_hover_state(ui, area_resp.response.rect, explorer_btn_rect);
    }

    fn panel_rect(anim: f32, rail_rect: egui::Rect) -> egui::Rect {
        egui::Rect::from_min_size(
            egui::pos2(rail_rect.right() + HOVER_PANEL_GAP, rail_rect.top()),
            egui::vec2(
                crate::shell::FILE_TREE_PANEL_DEFAULT_WIDTH * anim,
                rail_rect.height(),
            ),
        )
    }

    fn render_panel(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        anim: f32,
        rail_rect: egui::Rect,
        panel_rect: egui::Rect,
    ) -> egui::InnerResponse<()> {
        egui::Area::new(egui::Id::new("explorer_hover_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel_rect.min)
            .show(ui.ctx(), |ui| {
                let frame = Self::panel_frame(ui, anim);
                frame.show(ui, |ui| {
                    Self::render_explorer(ui, app, panel_rect, rail_rect)
                });
            })
    }

    fn panel_frame(ui: &egui::Ui, anim: f32) -> egui::Frame {
        egui::Frame::window(ui.style())
            .fill(ui.visuals().window_fill().gamma_multiply(anim))
            .shadow(egui::Shadow {
                color: crate::theme_bridge::ThemeBridgeOps::from_black_alpha(
                    (anim * HOVER_SHADOW_ALPHA) as u8,
                ),
                ..Default::default()
            })
            .inner_margin(egui::Margin::ZERO)
            .corner_radius(egui::CornerRadius {
                ne: HOVER_PANEL_ROUNDING,
                se: HOVER_PANEL_ROUNDING,
                nw: 0,
                sw: 0,
            })
    }

    fn render_explorer(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        panel_rect: egui::Rect,
        _rail_rect: egui::Rect,
    ) {
        ui.set_width(panel_rect.width());
        ui.set_min_height(panel_rect.height());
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

    fn update_hover_state(
        ui: &mut egui::Ui,
        panel_rect: egui::Rect,
        button_rect: Option<egui::Rect>,
    ) {
        let pos = ui.input(|input| input.pointer.hover_pos());
        let inside = pos.is_some_and(|pos| {
            panel_rect.expand(EXPLORER_HOVER_MARGIN).contains(pos)
                || button_rect.is_some_and(|rect| rect.expand(EXPLORER_HOVER_MARGIN).contains(pos))
        });
        if !inside && pos.is_some() && !ui.ctx().any_popup_open() {
            ui.ctx()
                .data_mut(|data| data.insert_temp(egui::Id::new("explorer_hover_open"), false));
        }
    }
}
