/* WHY: Encapsulated sidebar settings logic for better maintainability and state isolation. */

use super::super::fullscreen::FULLSCREEN_PADDING;
use eframe::egui;

mod panel;

pub const SETTINGS_PANEL_WIDTH: f32 = 250.0;
pub const SETTINGS_PADDING_TOP: f32 = 20.0;
pub const SETTINGS_ITEM_SPACING: f32 = 12.0;
pub const SETTINGS_TAB_WIDTH: f32 = 24.0;
pub const SETTINGS_TAB_HEIGHT: f32 = 48.0;
pub const SETTINGS_TAB_RADIUS: u8 = 8;
pub const SETTINGS_BORDER_WIDTH: f32 = 1.5;

pub struct SlideshowSettingsOps;

impl SlideshowSettingsOps {
    pub fn render_slideshow_settings_sidebar(
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        layout: &mut crate::state::layout::LayoutState,
        blocker_rect: egui::Rect,
        opacity: f32,
    ) {
        let (open_factor, panel_rect, toggle_btn_rect) =
            Self::sidebar_geometry(ctx, layout, blocker_rect);
        Self::consume_slideshow_settings_sidebar_input(
            ui,
            panel_rect,
            toggle_btn_rect,
            open_factor,
        );
        let (text_color, bg_color) = Self::sidebar_colors(ctx, opacity);
        Self::render_sidebar_toggle(
            ui,
            layout,
            toggle_btn_rect,
            open_factor,
            text_color,
            bg_color,
        );
        if open_factor > 0.0 {
            panel::render(ctx, ui, layout, panel_rect, bg_color);
        }
    }

    fn sidebar_geometry(
        ctx: &egui::Context,
        layout: &crate::state::layout::LayoutState,
        blocker_rect: egui::Rect,
    ) -> (f32, egui::Rect, egui::Rect) {
        let open_factor = ctx.animate_bool(
            egui::Id::new("slideshow_settings_anim"),
            layout.slideshow_settings_open,
        );
        let panel_x = blocker_rect.right() - (SETTINGS_PANEL_WIDTH * open_factor);
        let panel_rect = egui::Rect::from_min_size(
            egui::pos2(panel_x, blocker_rect.top()),
            egui::vec2(SETTINGS_PANEL_WIDTH, blocker_rect.height()),
        );
        let size = egui::vec2(SETTINGS_TAB_WIDTH, SETTINGS_TAB_HEIGHT);
        let toggle_rect = egui::Rect::from_min_size(
            egui::pos2(panel_x - size.x, blocker_rect.center().y - size.y / 2.0),
            size,
        );
        (open_factor, panel_rect, toggle_rect)
    }

    fn sidebar_colors(ctx: &egui::Context, opacity: f32) -> (egui::Color32, egui::Color32) {
        let text = ctx
            .data(|d| {
                d.get_temp::<katana_platform::theme::ThemeColors>(egui::Id::new(
                    "katana_theme_colors",
                ))
            })
            .map_or(crate::theme_bridge::BLACK, |tc| {
                crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(tc.preview.text)
            })
            .gamma_multiply(opacity);
        let bg = ctx
            .data(|d| {
                d.get_temp::<katana_platform::theme::ThemeColors>(egui::Id::new(
                    "katana_theme_colors",
                ))
            })
            .map_or(crate::theme_bridge::WHITE, |tc| {
                crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(tc.system.panel_background)
            })
            .gamma_multiply(opacity);
        (text, bg)
    }

    fn render_sidebar_toggle(
        ui: &mut egui::Ui,
        layout: &mut crate::state::layout::LayoutState,
        toggle_rect: egui::Rect,
        open_factor: f32,
        text_color: egui::Color32,
        bg_color: egui::Color32,
    ) {
        let rounding = egui::CornerRadius {
            nw: SETTINGS_TAB_RADIUS,
            sw: SETTINGS_TAB_RADIUS,
            ne: 0,
            se: 0,
        };
        ui.painter().rect_filled(toggle_rect, rounding, bg_color);
        if open_factor > 0.0 {
            ui.painter().line_segment(
                [toggle_rect.right_top(), toggle_rect.right_bottom()],
                egui::Stroke::new(SETTINGS_BORDER_WIDTH, bg_color),
            );
        }
        Self::render_toggle_button(ui, layout, toggle_rect, text_color);
    }

    fn render_toggle_button(
        ui: &mut egui::Ui,
        layout: &mut crate::state::layout::LayoutState,
        toggle_rect: egui::Rect,
        text_color: egui::Color32,
    ) {
        let icon = if layout.slideshow_settings_open {
            crate::icon::Icon::ChevronRight
        } else {
            crate::icon::Icon::Settings
        };
        let response = ui.put(
            toggle_rect,
            egui::Button::image(icon.image(crate::icon::IconSize::Medium).tint(text_color))
                .fill(crate::theme_bridge::TRANSPARENT)
                .frame(false),
        );
        let msgs = crate::i18n::I18nOps::get();
        if response
            .on_hover_text(&msgs.preview.slideshow_settings)
            .clicked()
        {
            layout.slideshow_settings_open = !layout.slideshow_settings_open;
        }
    }

    fn consume_slideshow_settings_sidebar_input(
        ui: &mut egui::Ui,
        panel_rect: egui::Rect,
        toggle_btn_rect: egui::Rect,
        open_factor: f32,
    ) {
        let consume_rect = if open_factor > 0.0 {
            panel_rect.union(toggle_btn_rect)
        } else {
            toggle_btn_rect
        };

        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "slideshow_settings_sidebar_input_blocker",
            consume_rect,
        );
    }
}
