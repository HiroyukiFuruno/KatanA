use super::types::*;
use crate::app_state::{AppAction, AppState};
use crate::settings::*;

mod diff_mode;
mod editor;
mod general;
mod ingest;
mod performance;

impl BehaviorTabOps {
    pub(crate) fn render_behavior_tab(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
    ) -> Option<AppAction> {
        let behavior_msgs = &crate::i18n::I18nOps::get().settings.behavior;
        if let Some(action) = general::BehaviorGeneralOps::render(ui, state) {
            return Some(action);
        }
        ui.add_space(SUBSECTION_SPACING);

        ui.label(egui::RichText::new(&behavior_msgs.editor_behavior_section_title).strong());
        ui.add_space(SETTINGS_TOGGLE_SPACING);
        ui.indent("behavior_editor_settings_body", |ui| {
            editor::BehaviorEditorOps::render(ui, state);
            ui.add_space(SUBSECTION_SPACING);
            diff_mode::BehaviorDiffModeOps::render(ui, state);
        });
        ui.add_space(SUBSECTION_SPACING);
        ingest::BehaviorIngestOps::render(ui, state);
        ui.add_space(SUBSECTION_SPACING);
        performance::BehaviorPerformanceOps::render(ui, state);
        ui.add_space(SUBSECTION_SPACING);

        Self::slideshow(ui, state);
        ui.add_space(SUBSECTION_SPACING);
        Self::startup(ui, state);
        ui.add_space(SUBSECTION_SPACING);
        ui.indent("cache_settings_body", |ui| {
            ui.button(&behavior_msgs.clear_http_cache).clicked()
        })
        .inner
        .then_some(AppAction::ClearAllCaches)
    }
    fn toggle(
        ui: &mut egui::Ui,
        state: &mut AppState,
        label: &str,
        field: fn(&mut katana_platform::AppSettings) -> &mut bool,
    ) -> bool {
        let value = field(state.config.settings.settings_mut());
        let changed = ui
            .add(crate::widgets::LabeledToggle::new(label, value))
            .changed();
        if changed {
            let _ = state.config.try_save_settings();
        }
        changed
    }
    fn slideshow(ui: &mut egui::Ui, state: &mut AppState) {
        let preview_msgs = &crate::i18n::I18nOps::get().preview;
        ui.label(egui::RichText::new(&preview_msgs.slideshow_settings).strong());
        ui.add_space(SETTINGS_TOGGLE_SPACING);

        ui.indent("slideshow_settings_body", |ui| {
            if Self::toggle(ui, state, &preview_msgs.highlight_hover, |s| {
                &mut s.behavior.slideshow_hover_highlight
            }) {
                state.layout.slideshow_hover_highlight = state
                    .config
                    .settings
                    .settings()
                    .behavior
                    .slideshow_hover_highlight;
            }
            ui.add_space(SETTINGS_TOGGLE_SPACING);
            if Self::toggle(ui, state, &preview_msgs.show_diagram_controls, |s| {
                &mut s.behavior.slideshow_show_diagram_controls
            }) {
                state.layout.slideshow_show_diagram_controls = state
                    .config
                    .settings
                    .settings()
                    .behavior
                    .slideshow_show_diagram_controls;
            }
        });
    }
    fn startup(ui: &mut egui::Ui, state: &mut AppState) {
        let behavior_msgs = &crate::i18n::I18nOps::get().settings.behavior;
        ui.label(egui::RichText::new(&behavior_msgs.startup_behavior_section_title).strong());
        ui.add_space(SETTINGS_TOGGLE_SPACING);
        ui.indent("startup_behavior_settings_body", |ui| {
            Self::toggle(ui, state, &behavior_msgs.toc_default_visible, |s| {
                &mut s.layout.toc_default_visible
            });
            ui.add_space(SETTINGS_TOGGLE_SPACING);
            Self::toggle(ui, state, &behavior_msgs.explorer_default_visible, |s| {
                &mut s.layout.explorer_default_visible
            });
        });
    }
}
