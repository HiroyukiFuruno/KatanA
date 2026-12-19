use super::side_panels::{
    PANEL_ANIM_SPEED, PANEL_HEAD_SPACE, PANEL_HOVER_MARGIN, PANEL_ITEM_SPACE, PANEL_WIDTH,
    POPUP_GAP, POPUP_PADDING, POPUP_ROUNDING, POPUP_SHADOW_ALPHA, PreviewSidePanels,
};
use crate::app_state::AppAction;
use eframe::egui;

const SLIDESHOW_BTN_H: f32 = 44.0;
const SLIDESHOW_BTN_ROUNDING: f32 = 8.0;
const STORY_RIGHT_MARGIN: f32 = 8.0;

impl<'a> PreviewSidePanels<'a> {
    /// Render the story/slideshow popup as a foreground overlay.
    pub(super) fn render_story(&mut self, ui: &mut egui::Ui) {
        let Some((anim, panel_x, panel_y, panel_height, mut keep_open)) =
            self.story_overlay_setup(ui)
        else {
            return;
        };

        let area_resp = self.render_story_area(ui, panel_x, panel_y, panel_height, anim);
        self.update_story_visibility(ui, area_resp, &mut keep_open);
    }

    fn story_overlay_setup(&mut self, ui: &mut egui::Ui) -> Option<(f32, f32, f32, f32, bool)> {
        let anim = ui.ctx().animate_bool_with_time(
            egui::Id::new("story_panel_anim"),
            self.app.state.layout.show_story_panel,
            PANEL_ANIM_SPEED,
        );
        if anim == 0.0 {
            return None;
        }
        let sidebar_rect = self.sidebar_rect?;
        let keep_open = self.app.state.layout.show_story_panel
            && ui
                .input(|i| i.pointer.hover_pos())
                .zip(self.story_btn_rect)
                .is_some_and(|(pos, rect)| rect.expand(PANEL_HOVER_MARGIN).contains(pos));
        let panel_x = sidebar_rect.left() - PANEL_WIDTH * anim - POPUP_GAP;
        let panel_y = sidebar_rect.top();
        let panel_height = sidebar_rect.height();
        let panel_rect = egui::Rect::from_min_size(
            egui::pos2(panel_x, panel_y),
            egui::vec2(PANEL_WIDTH, panel_height),
        );
        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "preview_story_overlay_input_blocker",
            panel_rect,
        );
        Some((anim, panel_x, panel_y, panel_height, keep_open))
    }

    fn render_story_area(
        &mut self,
        ui: &mut egui::Ui,
        panel_x: f32,
        panel_y: f32,
        panel_height: f32,
        animation: f32,
    ) -> egui::InnerResponse<()> {
        egui::Area::new(egui::Id::new("preview_story_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(panel_x, panel_y))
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
                        ui.set_min_height(panel_height);
                        self.render_story_inner(ui);
                    });
            })
    }

    fn update_story_visibility(
        &mut self,
        ui: &egui::Ui,
        area: egui::InnerResponse<()>,
        keep_open: &mut bool,
    ) {
        if !self.app.state.layout.show_story_panel {
            return;
        }
        if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
            let over_overlay = area.response.rect.expand(PANEL_HOVER_MARGIN).contains(pos);
            let over_any_btn = [
                self.export_btn_rect,
                self.story_btn_rect,
                self.tools_btn_rect,
            ]
            .iter()
            .any(|r| r.is_some_and(|rect| rect.expand(PANEL_HOVER_MARGIN).contains(pos)));
            if over_overlay || over_any_btn {
                *keep_open = true;
            }
        }
        if !*keep_open && ui.input(|i| i.pointer.hover_pos().is_some()) {
            self.app.state.layout.show_story_panel = false;
        }
    }

    fn render_story_inner(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add_space(PANEL_HEAD_SPACE);

            ui.indent("story_content", |ui| {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = PANEL_ITEM_SPACE;
                    /* WHY: Reserve right margin so LabeledToggle doesn't clip. */
                    ui.set_max_width(ui.available_width() - STORY_RIGHT_MARGIN);
                    let i18n = crate::i18n::I18nOps::get();
                    self.story_options(ui);
                    ui.add_space(PANEL_ITEM_SPACE);

                    let start_btn = egui::Button::image_and_text(
                        crate::Icon::Action.ui_image(ui, crate::icon::IconSize::Medium),
                        i18n.preview.toggle_slideshow.clone(),
                    )
                    .min_size(egui::vec2(ui.available_width(), SLIDESHOW_BTN_H))
                    .corner_radius(egui::CornerRadius::same(SLIDESHOW_BTN_ROUNDING as u8));

                    if ui.add(start_btn).clicked() {
                        self.app.pending_action = AppAction::ToggleSlideshow;
                    }
                });
            });
        });
    }
    fn story_options(&mut self, ui: &mut egui::Ui) {
        let i18n = crate::i18n::I18nOps::get();

        let mut hover = self.app.state.layout.slideshow_hover_highlight;
        let hover_resp = ui.add(
            crate::widgets::LabeledToggle::new(i18n.preview.highlight_hover.clone(), &mut hover)
                .position(crate::widgets::TogglePosition::Right)
                .alignment(crate::widgets::ToggleAlignment::SpaceBetween),
        );
        if hover_resp.changed() {
            self.app.pending_action = AppAction::ToggleSlideshowHoverHighlight;
        }

        let mut controls = self.app.state.layout.slideshow_show_diagram_controls;
        let controls_resp = ui.add(
            crate::widgets::LabeledToggle::new(
                i18n.preview.show_diagram_controls.clone(),
                &mut controls,
            )
            .position(crate::widgets::TogglePosition::Right)
            .alignment(crate::widgets::ToggleAlignment::SpaceBetween),
        );
        if controls_resp.changed() {
            self.app.pending_action = AppAction::ToggleSlideshowShowDiagramControls;
        }
    }
}
