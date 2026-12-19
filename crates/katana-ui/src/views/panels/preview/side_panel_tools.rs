use super::side_panels::{
    PANEL_ANIM_SPEED, PANEL_HOVER_MARGIN, PANEL_WIDTH, POPUP_GAP, POPUP_PADDING, POPUP_ROUNDING,
    POPUP_SHADOW_ALPHA, PreviewSidePanels,
};
use eframe::egui;

impl<'a> PreviewSidePanels<'a> {
    /// Render the tools popup as a foreground overlay.
    pub(super) fn render_tools(&mut self, ui: &mut egui::Ui) {
        let anim = ui.ctx().animate_bool_with_time(
            egui::Id::new("tools_panel_anim"),
            self.app.state.layout.show_tools_panel,
            PANEL_ANIM_SPEED,
        );

        if anim == 0.0 {
            return;
        }

        let Some(sidebar_rect) = self.sidebar_rect else {
            return;
        };
        let panel_x = sidebar_rect.left() - PANEL_WIDTH * anim - POPUP_GAP;
        let panel_y = sidebar_rect.top();
        let panel_height = sidebar_rect.height();
        let panel_rect = egui::Rect::from_min_size(
            egui::pos2(panel_x, panel_y),
            egui::vec2(PANEL_WIDTH, panel_height),
        );
        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "preview_tools_overlay_input_blocker",
            panel_rect,
        );
        let rect = self.tools_overlay(ui, panel_rect, anim);
        self.tools_visibility(ui, rect);
    }
    fn tools_overlay(
        &mut self,
        ui: &mut egui::Ui,
        panel: egui::Rect,
        animation_f32: f32,
    ) -> egui::Rect {
        let area_resp = egui::Area::new(egui::Id::new("preview_tools_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel.min)
            .show(ui.ctx(), |ui| {
                Self::tools_frame(ui, animation_f32).show(ui, |ui| {
                    ui.set_width(PANEL_WIDTH);
                    ui.set_min_height(panel.height());
                    self.render_tools_inner(ui);
                });
            });
        area_resp.response.rect
    }
    fn tools_frame(ui: &egui::Ui, animation_f32: f32) -> egui::Frame {
        let mut window_fill = ui.visuals().window_fill();
        window_fill = window_fill.gamma_multiply(animation_f32);
        let shadow_color = crate::theme_bridge::ThemeBridgeOps::from_black_alpha(
            (animation_f32 * (POPUP_SHADOW_ALPHA as f32)) as u8,
        );

        egui::Frame::window(ui.style())
            .fill(window_fill)
            .shadow(egui::Shadow {
                color: shadow_color,
                ..Default::default()
            })
            .inner_margin(egui::Margin::same(POPUP_PADDING))
            .corner_radius(POPUP_ROUNDING)
    }
    fn tools_visibility(&mut self, ui: &egui::Ui, rect: egui::Rect) {
        if self.app.state.layout.show_tools_panel
            && let Some(pos) = ui.input(|i| i.pointer.hover_pos())
        {
            let over_any_btn = [
                self.export_btn_rect,
                self.story_btn_rect,
                self.tools_btn_rect,
            ]
            .iter()
            .any(|r| r.is_some_and(|rect| rect.expand(PANEL_HOVER_MARGIN).contains(pos)));
            let panel_hover = rect.expand(PANEL_HOVER_MARGIN).contains(pos);
            if !over_any_btn && !panel_hover {
                self.app.state.layout.show_tools_panel = false;
            }
        }
    }
}
