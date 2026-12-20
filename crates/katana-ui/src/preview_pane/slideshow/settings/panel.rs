use eframe::egui;

pub(super) fn render(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    layout: &mut crate::state::layout::LayoutState,
    panel_rect: egui::Rect,
    bg_color: egui::Color32,
) {
    ui.painter().rect_filled(panel_rect, 0.0, bg_color);
    ui.painter().line_segment(
        [panel_rect.left_top(), panel_rect.left_bottom()],
        ui.visuals().window_stroke(),
    );
    let mut child_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    egui::Frame::NONE
        .inner_margin(super::super::settings::FULLSCREEN_PADDING)
        .show(&mut child_ui, |ui| {
            ui.add_space(super::super::settings::SETTINGS_PADDING_TOP);
            render_toggles(ctx, ui, layout);
        });
}

fn render_toggles(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    layout: &mut crate::state::layout::LayoutState,
) {
    render_hover_toggle(ctx, ui, layout);
    ui.add_space(super::super::settings::SETTINGS_ITEM_SPACING);
    render_controls_toggle(ctx, ui, layout);
}

fn render_hover_toggle(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    layout: &mut crate::state::layout::LayoutState,
) {
    let msgs = crate::i18n::I18nOps::get();
    if ui
        .add(
            crate::widgets::LabeledToggle::new(
                &msgs.preview.highlight_hover,
                &mut layout.slideshow_hover_highlight,
            )
            .position(crate::widgets::TogglePosition::Right)
            .alignment(crate::widgets::ToggleAlignment::SpaceBetween),
        )
        .changed()
    {
        ctx.request_repaint();
    }
}

fn render_controls_toggle(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    layout: &mut crate::state::layout::LayoutState,
) {
    let msgs = crate::i18n::I18nOps::get();
    if ui
        .add(
            crate::widgets::LabeledToggle::new(
                &msgs.preview.show_diagram_controls,
                &mut layout.slideshow_show_diagram_controls,
            )
            .position(crate::widgets::TogglePosition::Right)
            .alignment(crate::widgets::ToggleAlignment::SpaceBetween),
        )
        .changed()
    {
        ctx.request_repaint();
    }
}
