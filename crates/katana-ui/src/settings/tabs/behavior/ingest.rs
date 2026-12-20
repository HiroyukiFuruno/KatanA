use crate::app_state::AppState;
use crate::settings::*;
use eframe::egui;

pub struct BehaviorIngestOps;

const INGEST_TEXT_FIELD_WIDTH: f32 = 300.0;

impl BehaviorIngestOps {
    pub(super) fn render(ui: &mut egui::Ui, state: &mut AppState) {
        let msgs = &crate::i18n::I18nOps::get().settings.behavior;

        ui.label(egui::RichText::new(&msgs.ingest_section_title).strong());
        ui.add_space(SETTINGS_TOGGLE_SPACING);

        ui.indent("ingest_settings_body", |ui| {
            Self::render_body(ui, state, msgs);
        });
    }

    fn render_body(
        ui: &mut egui::Ui,
        state: &mut AppState,
        msgs: &crate::i18n::SettingsBehaviorMessages,
    ) {
        Self::text(ui, state, &msgs.ingest_image_save_directory, |s| {
            &mut s.ingest.image_save_directory
        });
        ui.add_space(SETTINGS_TOGGLE_SPACING);
        Self::text(ui, state, &msgs.ingest_image_name_format, |s| {
            &mut s.ingest.image_name_format
        });
        ui.add_space(SETTINGS_TOGGLE_SPACING);
        super::BehaviorTabOps::toggle(ui, state, &msgs.ingest_create_directory, |s| {
            &mut s.ingest.create_directory_if_not_exists
        });
    }
    fn text(
        ui: &mut egui::Ui,
        state: &mut AppState,
        label: &str,
        field: fn(&mut katana_platform::AppSettings) -> &mut String,
    ) {
        crate::widgets::AlignCenter::new()
            .left(|ui| ui.label(label))
            .right(|ui| {
                let value = field(state.config.settings.settings_mut());
                let response = ui
                    .add(egui::TextEdit::singleline(value).desired_width(INGEST_TEXT_FIELD_WIDTH));
                if response.changed() {
                    let _ = state.config.try_save_settings();
                }
                response
            })
            .show(ui);
    }
}
