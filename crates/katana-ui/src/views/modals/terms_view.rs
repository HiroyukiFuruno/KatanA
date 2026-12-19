use crate::app_state::AppAction;
use crate::widgets::StyledComboBox;
use eframe::egui;

const WIDTH: f32 = 600.0;
const TITLE_SIZE: f32 = 28.0;
const INNER_MARGIN: f32 = 24.0;
const CANVAS_MARGIN: f32 = 16.0;
const ROUNDING_LARGE: f32 = 12.0;
const ROUNDING_SMALL: f32 = 8.0;
const SPACING_SMALL: f32 = 8.0;
const SPACING_MEDIUM: f32 = 20.0;
const SPACING_XLARGE: f32 = 32.0;
const BUTTON_WIDTH: f32 = 120.0;
const BUTTON_HEIGHT: f32 = 40.0;
const BUTTON_TEXT_SIZE: f32 = 16.0;
const BUTTON_SPACING: f32 = 24.0;
const SCROLL_HEIGHT_RATIO: f32 = 0.5;
const CENTER_OFFSET_RATIO: f32 = 0.1;
const LANG_SELECT_WIDTH: f32 = 140.0;

pub(super) fn render(ui: &mut egui::Ui, version: &str, pending_action: &mut AppAction) {
    let terms = crate::i18n::I18nOps::get().terms.clone();
    egui::CentralPanel::default()
        .frame(egui::Frame::central_panel(&ui.ctx().global_style()).inner_margin(0.0))
        .show_inside(ui, |ui| {
            let content_width = ui.available_width().min(WIDTH);
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * CENTER_OFFSET_RATIO);
                ui.set_width(content_width);
                egui::Frame::window(ui.style())
                    .inner_margin(INNER_MARGIN)
                    .corner_radius(ROUNDING_LARGE)
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            render_terms_body(ui, &terms, version, pending_action)
                        });
                    });
            });
        });
}

fn render_terms_body(
    ui: &mut egui::Ui,
    terms: &crate::i18n::TermsMessages,
    version: &str,
    action: &mut AppAction,
) {
    ui.heading(
        egui::RichText::new(&terms.title)
            .size(TITLE_SIZE)
            .strong()
            .color(ui.visuals().strong_text_color()),
    );
    ui.add_space(SPACING_SMALL);
    render_language_row(ui, terms, version, action);
    ui.add_space(SPACING_MEDIUM);
    ui.separator();
    ui.add_space(SPACING_MEDIUM);
    render_terms_content(ui, terms);
    ui.add_space(SPACING_XLARGE);
    render_terms_actions(ui, terms, version, action);
    ui.add_space(SPACING_MEDIUM);
}

fn render_language_row(
    ui: &mut egui::Ui,
    terms: &crate::i18n::TermsMessages,
    version: &str,
    action: &mut AppAction,
) {
    crate::widgets::AlignCenter::new()
        .shrink_to_fit(true)
        .content(|ui| {
            ui.label(
                egui::RichText::new(crate::i18n::I18nOps::tf(
                    &terms.version_label,
                    &[("version", version)],
                ))
                .weak(),
            );
            render_language_selector(ui, action);
        })
        .show(ui);
}

fn render_language_selector(ui: &mut egui::Ui, action: &mut AppAction) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let current = crate::i18n::I18nOps::get_language();
        let name = crate::i18n::I18nOps::supported_languages()
            .iter()
            .find(|(code, _)| *code == current)
            .map(|(_, name)| name.as_str())
            .unwrap_or("English");
        StyledComboBox::new("terms_lang_select", name)
            .width(LANG_SELECT_WIDTH)
            .show(ui, |ui| {
                for (code, label) in crate::i18n::I18nOps::supported_languages() {
                    if ui
                        .add(
                            egui::Button::selectable(current == *code, label)
                                .frame_when_inactive(true),
                        )
                        .clicked()
                    {
                        *action = AppAction::ChangeLanguage(code.clone());
                    }
                }
            });
    });
}

fn render_terms_content(ui: &mut egui::Ui, terms: &crate::i18n::TermsMessages) {
    egui::Frame::canvas(ui.style())
        .inner_margin(CANVAS_MARGIN)
        .corner_radius(ROUNDING_SMALL)
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height() * SCROLL_HEIGHT_RATIO);
            egui::ScrollArea::vertical()
                .max_height(ui.available_height() * SCROLL_HEIGHT_RATIO)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(&terms.content).wrap());
                });
        });
}

fn render_terms_actions(
    ui: &mut egui::Ui,
    terms: &crate::i18n::TermsMessages,
    version: &str,
    action: &mut AppAction,
) {
    crate::widgets::AlignCenter::new()
        .shrink_to_fit(true)
        .content(|ui| {
            let outer_spacing = (ui.available_width() - BUTTON_WIDTH * 2.0 - BUTTON_SPACING) / 2.0;
            if outer_spacing > 0.0 {
                ui.add_space(outer_spacing);
            }
            render_accept_button(ui, terms, version, action);
            ui.add_space(BUTTON_SPACING);
            render_decline_button(ui, terms, action);
        })
        .show(ui);
}

fn render_accept_button(
    ui: &mut egui::Ui,
    terms: &crate::i18n::TermsMessages,
    version: &str,
    action: &mut AppAction,
) {
    let button = egui::Button::new(
        egui::RichText::new(&terms.accept)
            .strong()
            .size(BUTTON_TEXT_SIZE),
    )
    .min_size(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT))
    .corner_radius(ROUNDING_SMALL);
    if ui
        .add(button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        *action = AppAction::AcceptTerms(version.to_string());
    }
}

fn render_decline_button(
    ui: &mut egui::Ui,
    terms: &crate::i18n::TermsMessages,
    action: &mut AppAction,
) {
    let button = egui::Button::new(egui::RichText::new(&terms.decline).size(BUTTON_TEXT_SIZE))
        .min_size(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT))
        .corner_radius(ROUNDING_SMALL);
    if ui
        .add(button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        *action = AppAction::DeclineTerms;
    }
}
