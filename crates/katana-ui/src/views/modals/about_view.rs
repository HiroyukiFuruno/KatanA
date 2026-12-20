use super::super::about_widgets::{about_link_row, about_row, about_section_header};
use crate::about_info::AboutInfo;
use crate::app_state::AppAction;
use eframe::egui;

const ICON_SIZE: f32 = 64.0;
const HEADING_SIZE: f32 = 20.0;
const DESCRIPTION_SIZE: f32 = 12.0;
const SECTION_HEADER_SIZE: f32 = 13.0;
const SECTION_SPACING: f32 = 8.0;
const HEADING_SPACING: f32 = 8.0;
const SECTION_HEADER_BOTTOM: f32 = 2.0;

pub(super) fn render_body(
    ui: &mut egui::Ui,
    icon: Option<&egui::TextureHandle>,
    action: &mut AppAction,
    info: AboutInfo,
) {
    render_identity(ui, icon, info.product_name, info.description);
    let messages = &crate::i18n::I18nOps::get().about;
    render_basic_info(ui, messages, &info);
    render_runtime_info(ui, messages, &info);
    render_license(ui, messages, info.license);
    render_links(ui, messages, &info);
    render_support(ui, messages, info.sponsor_url, action);
}

fn render_identity(
    ui: &mut egui::Ui,
    icon: Option<&egui::TextureHandle>,
    name: &str,
    description: &str,
) {
    ui.vertical_centered(|ui| {
        ui.add_space(HEADING_SPACING);
        if let Some(texture) = icon {
            ui.image(egui::load::SizedTexture::new(
                texture.id(),
                egui::vec2(ICON_SIZE, ICON_SIZE),
            ));
            ui.add_space(SECTION_SPACING);
        }
        ui.heading(egui::RichText::new(name).strong().size(HEADING_SIZE));
        ui.label(
            egui::RichText::new(description)
                .weak()
                .size(DESCRIPTION_SIZE),
        );
        ui.add_space(HEADING_SPACING);
    });
}

fn render_basic_info(ui: &mut egui::Ui, messages: &crate::i18n::AboutMessages, info: &AboutInfo) {
    about_section_header(
        ui,
        &messages.basic_info,
        SECTION_HEADER_SIZE,
        SECTION_HEADER_BOTTOM,
    );
    about_row(ui, &messages.version, &format!("v{}", info.version));
    about_row(ui, &messages.build, info.build);
    about_row(ui, &messages.copyright, info.copyright);
    ui.add_space(SECTION_SPACING);
}

fn render_runtime_info(ui: &mut egui::Ui, messages: &crate::i18n::AboutMessages, info: &AboutInfo) {
    about_section_header(
        ui,
        &messages.runtime,
        SECTION_HEADER_SIZE,
        SECTION_HEADER_BOTTOM,
    );
    about_row(ui, &messages.platform, &info.system.os);
    about_row(ui, &messages.architecture, &info.system.arch);
    about_row(ui, &messages.rust, &info.system.rustc_version);
    ui.add_space(SECTION_SPACING);
}

fn render_license(ui: &mut egui::Ui, messages: &crate::i18n::AboutMessages, license: &str) {
    about_section_header(
        ui,
        &messages.license,
        SECTION_HEADER_SIZE,
        SECTION_HEADER_BOTTOM,
    );
    about_row(ui, &messages.license, license);
    ui.add_space(SECTION_SPACING);
}

fn render_links(ui: &mut egui::Ui, messages: &crate::i18n::AboutMessages, info: &AboutInfo) {
    about_section_header(
        ui,
        &messages.links,
        SECTION_HEADER_SIZE,
        SECTION_HEADER_BOTTOM,
    );
    render_link_rows(ui, messages, info);
    ui.add_space(SECTION_SPACING);
}

fn render_link_rows(ui: &mut egui::Ui, messages: &crate::i18n::AboutMessages, info: &AboutInfo) {
    about_link_row(
        ui,
        &messages.source_code,
        info.repository,
        crate::Icon::Github,
    );
    about_link_row(
        ui,
        &messages.documentation,
        info.docs_url,
        crate::Icon::Document,
    );
    about_link_row(
        ui,
        &messages.official_website,
        info.website_url,
        crate::Icon::ExternalLink,
    );
    about_link_row(
        ui,
        &messages.report_issue,
        info.issues_url,
        crate::Icon::Bug,
    );
}

fn render_support(
    ui: &mut egui::Ui,
    messages: &crate::i18n::AboutMessages,
    sponsor_url: &str,
    action: &mut AppAction,
) {
    about_section_header(
        ui,
        &messages.support,
        SECTION_HEADER_SIZE,
        SECTION_HEADER_BOTTOM,
    );
    if sponsor_url.is_empty() {
        render_release_notes(ui, action);
    } else {
        about_link_row(ui, &messages.sponsor, sponsor_url, crate::Icon::Heart);
    }
    ui.add_space(SECTION_SPACING);
}

fn render_release_notes(ui: &mut egui::Ui, action: &mut AppAction) {
    let label = crate::i18n::I18nOps::get().menu.release_notes.clone();
    let hover = label.clone();
    crate::widgets::AlignCenter::new()
        .interactive(false)
        .left(|ui| {
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.add(crate::Icon::Document.ui_image(ui, crate::icon::IconSize::Medium))
            })
            .inner
        })
        .left(|ui| ui.label(egui::RichText::new(label.clone()).weak()))
        .right(|ui| {
            let button = crate::Icon::ExternalLink
                .button(ui, crate::icon::IconSize::Small)
                .frame(false);
            let response = ui.add(button).on_hover_text(hover);
            if response.clicked() {
                *action = AppAction::ShowReleaseNotes;
            }
            response
        })
        .show(ui);
}
