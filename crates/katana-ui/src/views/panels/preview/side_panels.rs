pub use super::side_panel_types::*;
use eframe::egui;

pub(super) const PREVIEW_SIDE_BAR_WIDTH: f32 = 32.0;
pub(super) const PREVIEW_SIDE_BAR_MARGIN: f32 = 2.0;
pub(super) const PREVIEW_SIDE_BAR_SPACING: f32 = 4.0;
pub(super) const LIGHT_MODE_ICON_BG: u8 = 245;
pub const PANEL_WIDTH: f32 = 260.0;
pub const SELECTABLE_H: f32 = 20.0;
pub(super) const PANEL_HEAD_SPACE: f32 = 8.0;
pub(super) const PANEL_ITEM_SPACE: f32 = 4.0;
pub(super) const PANEL_HOVER_MARGIN: f32 = 12.0;
pub(super) const PANEL_ANIM_SPEED: f32 = 0.15;
pub(super) const POPUP_ROUNDING: f32 = 8.0;
pub(super) const POPUP_PADDING: i8 = 0;
pub(super) const POPUP_SHADOW_ALPHA: u8 = 48;
pub(super) const POPUP_GAP: f32 = 2.0;

/* WHY: Prevents accidental panel switches while the pointer crosses buttons. */
pub(super) const HOVER_SWITCH_DELAY: f64 = 0.25;

impl<'a> PreviewSidePanels<'a> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.close_unavailable(ui);
        self.render_sidebar(ui);
        self.render_export(ui);
        self.render_story(ui);
        self.render_tools(ui);
        self.render_toc(ui);
    }
    fn close_unavailable(&mut self, ui: &egui::Ui) {
        use super::{DocumentOperation, PreviewMenu};
        let settings = super::PreviewMenuAvailability::settings_for_app(self.app);
        let allows = |menu| settings.allows(DocumentOperation::PreviewMenu(menu));
        let layout = &mut self.app.state.layout;
        layout.show_toc &= allows(PreviewMenu::Toc);
        layout.show_export_panel &= allows(PreviewMenu::Export);
        layout.show_story_panel &= allows(PreviewMenu::Story);
        layout.show_tools_panel &= allows(PreviewMenu::Tools);
        if !allows(PreviewMenu::Slideshow) {
            if layout.show_slideshow && !layout.was_os_fullscreen_before_slideshow {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
            layout.show_slideshow = false;
        }
    }
}

#[cfg(test)]
#[path = "side_panels/slideshow_tests.rs"]
mod slideshow_tests;
