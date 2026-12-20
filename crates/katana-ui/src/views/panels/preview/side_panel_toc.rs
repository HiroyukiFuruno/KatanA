use super::side_panels::{
    PANEL_ANIM_SPEED, PANEL_HOVER_MARGIN, PANEL_WIDTH, POPUP_GAP, POPUP_PADDING, POPUP_ROUNDING,
    POPUP_SHADOW_ALPHA, PreviewSidePanels,
};
use crate::shell_ui::TOC_PANEL_DEFAULT_WIDTH;
use eframe::egui;
#[inline]
fn toc_hover_id() -> egui::Id {
    egui::Id::new("toc_hover_open")
}

#[inline]
fn toc_cooldown_id() -> egui::Id {
    egui::Id::new("toc_hover_cooldown")
}
impl<'a> PreviewSidePanels<'a> {
    pub(super) fn render_toc(&mut self, ui: &mut egui::Ui) {
        let toc_visible = self.app.state.config.settings.settings().layout.toc_visible;
        if !toc_visible {
            return;
        }

        let show_toc = self.app.state.layout.show_toc;
        if show_toc {
            let doc_path = self.app.state.active_document().map(|d| d.path.clone());
            self.render_toc_as_panel(ui, doc_path.as_deref());
            return;
        }
        self.render_toc_hover(ui);
    }
    fn render_toc_hover(&mut self, ui: &mut egui::Ui) {
        let Some(anim) = self.hover_animation(ui) else {
            return;
        };
        let Some(panel_rect) = self.hover_rect(anim) else {
            return;
        };
        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "preview_toc_hover_overlay_input_blocker",
            panel_rect,
        );
        let doc_path = self.app.state.active_document().map(|d| d.path.clone());
        let (area, clicked_line) =
            self.render_toc_hover_area(ui, panel_rect, anim, doc_path.as_deref());
        self.apply_toc_click_scroll(clicked_line);
        self.update_hover_visibility(ui, area.response.rect);
    }
    fn hover_animation(&self, ui: &egui::Ui) -> Option<f32> {
        let hover_pos = ui.input(|i| i.pointer.hover_pos());
        let over_btn = self
            .toc_btn_rect
            .zip(hover_pos)
            .is_some_and(|(r, pos)| r.expand(PANEL_HOVER_MARGIN).contains(pos));
        let ctx = ui.ctx().clone();
        let in_cooldown: bool = ctx.data(|d| d.get_temp(toc_cooldown_id()).unwrap_or(false));
        let current_open: bool = ctx.data(|d| d.get_temp(toc_hover_id()).unwrap_or(false));
        if in_cooldown && !over_btn {
            ctx.data_mut(|d| d.insert_temp(toc_cooldown_id(), false));
        }
        let should_open = over_btn && !in_cooldown && !current_open;
        if should_open {
            ctx.data_mut(|d| d.insert_temp(toc_hover_id(), true));
        }
        let toc_hover_open = should_open || current_open;
        if !toc_hover_open {
            return None;
        }
        let anim = ctx.animate_bool_with_time(
            egui::Id::new("toc_panel_hover_anim"),
            true,
            PANEL_ANIM_SPEED,
        );
        (anim != 0.0).then_some(anim)
    }
    fn hover_rect(&self, anim: f32) -> Option<egui::Rect> {
        let sidebar_rect = self.sidebar_rect?;
        let panel_x = sidebar_rect.left() - PANEL_WIDTH * anim - POPUP_GAP;
        let panel_y = sidebar_rect.top();
        let panel_height = sidebar_rect.height();
        let panel_rect = egui::Rect::from_min_size(
            egui::pos2(panel_x, panel_y),
            egui::vec2(PANEL_WIDTH, panel_height),
        );
        Some(panel_rect)
    }
    fn update_hover_visibility(&self, ui: &egui::Ui, rect: egui::Rect) {
        let Some(pos) = ui.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let over_overlay = rect.expand(PANEL_HOVER_MARGIN).contains(pos);
        let over_toc_btn = self
            .toc_btn_rect
            .is_some_and(|r| r.expand(PANEL_HOVER_MARGIN).contains(pos));
        if !over_overlay && !over_toc_btn {
            ui.ctx().data_mut(|d| d.insert_temp(toc_hover_id(), false));
        }
    }

    fn render_toc_hover_area(
        &mut self,
        ui: &mut egui::Ui,
        panel_rect: egui::Rect,
        animation: f32,
        doc_path: Option<&std::path::Path>,
    ) -> (egui::InnerResponse<()>, Option<usize>) {
        let mut clicked_line = None;
        let area = egui::Area::new(egui::Id::new("preview_toc_hover_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel_rect.min)
            .show(ui.ctx(), |ui| {
                let fill = ui.visuals().window_fill().gamma_multiply(animation);
                let shadow = crate::theme_bridge::ThemeBridgeOps::from_black_alpha(
                    (animation * (POPUP_SHADOW_ALPHA as f32)) as u8,
                );
                egui::Frame::window(ui.style())
                    .fill(fill)
                    .shadow(egui::Shadow {
                        color: shadow,
                        ..Default::default()
                    })
                    .inner_margin(egui::Margin::same(POPUP_PADDING))
                    .corner_radius(POPUP_ROUNDING)
                    .show(ui, |ui| {
                        ui.set_width(PANEL_WIDTH);
                        ui.set_min_height(panel_rect.height());
                        clicked_line = self.toc_contents(ui, doc_path);
                    });
            });
        (area, clicked_line)
    }

    fn render_toc_as_panel(&mut self, ui: &mut egui::Ui, doc_path: Option<&std::path::Path>) {
        use katana_platform::settings::TocPosition;
        let settings = &self.app.state.config.settings;
        let position = settings.settings().layout.toc_position;
        let panel = match position {
            TocPosition::Left => egui::Panel::left("toc_panel"),
            TocPosition::Right => egui::Panel::right("toc_panel"),
        };
        let (response, clicked_line) = self.render_toc_panel(ui, panel, doc_path);
        let edge = match position {
            TocPosition::Left => [
                response.response.rect.right_top(),
                response.response.rect.right_bottom(),
            ],
            TocPosition::Right => [
                response.response.rect.left_top(),
                response.response.rect.left_bottom(),
            ],
        };
        ui.painter()
            .line_segment(edge, ui.visuals().window_stroke());
        self.apply_toc_click_scroll(clicked_line);
    }

    fn render_toc_panel(
        &mut self,
        ui: &mut egui::Ui,
        panel: egui::Panel,
        doc_path: Option<&std::path::Path>,
    ) -> (egui::InnerResponse<()>, Option<usize>) {
        let mut clicked_line = None;
        let response = panel
            .frame(crate::views::panels::toc::TocPanel::panel_frame(
                &ui.ctx().global_style(),
            ))
            .default_size(TOC_PANEL_DEFAULT_WIDTH)
            .show_inside(ui, |ui| {
                clicked_line = self.toc_contents(ui, doc_path);
            });
        (response, clicked_line)
    }
    fn toc_contents(&mut self, ui: &mut egui::Ui, path: Option<&std::path::Path>) -> Option<usize> {
        let path = path?;
        let preview = self.app.tab_previews.iter_mut().find(|p| p.path == path)?;
        crate::views::panels::toc::TocPanel::new(&mut preview.pane, &mut self.app.state)
            .show(ui)
            .0
    }
}
