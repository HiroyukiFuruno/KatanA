use crate::app_state::AppAction;

use eframe::egui;

#[path = "about_view.rs"]
mod about_view;

const WINDOW_WIDTH: f32 = 400.0;
const INNER_PADDING: f32 = 8.0;
fn render(
    ctx: &egui::Context,
    open: &mut bool,
    icon: Option<&egui::TextureHandle>,
    action: &mut AppAction,
) {
    let info = crate::about_info::AboutInfoOps::about_info();
    egui::Window::new(crate::i18n::I18nOps::get().menu.about.clone())
        .open(open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_width(WINDOW_WIDTH)
        .frame(egui::Frame::window(&ctx.global_style()).inner_margin(INNER_PADDING))
        .show(ctx, |ui| about_view::render_body(ui, icon, action, info));
}

pub(crate) struct AboutModal<'a> {
    pub open: &'a mut bool,
    pub icon: Option<&'a egui::TextureHandle>,
    pub action: &'a mut AppAction,
}

impl<'a> AboutModal<'a> {
    pub fn new(
        open: &'a mut bool,
        icon: Option<&'a egui::TextureHandle>,
        action: &'a mut AppAction,
    ) -> Self {
        Self { open, icon, action }
    }

    pub fn show(self, ctx: &egui::Context) {
        render(ctx, self.open, self.icon, self.action);
    }
}
