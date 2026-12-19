use super::BehaviorTabOps;
use crate::app_state::AppState;
use crate::settings::*;
use eframe::egui;

pub struct BehaviorEditorOps;

impl BehaviorEditorOps {
    pub(super) fn render(ui: &mut egui::Ui, state: &mut AppState) {
        let behavior_msgs = &crate::i18n::I18nOps::get().settings.behavior;

        BehaviorTabOps::toggle(ui, state, &behavior_msgs.confirm_close_dirty_tab, |s| {
            &mut s.behavior.confirm_close_dirty_tab
        });
        ui.add_space(SUBSECTION_SPACING);
        BehaviorTabOps::toggle(ui, state, &behavior_msgs.confirm_file_move, |s| {
            &mut s.behavior.confirm_file_move
        });
        ui.add_space(SUBSECTION_SPACING);
        BehaviorTabOps::toggle(ui, state, &behavior_msgs.scroll_sync, |s| {
            &mut s.behavior.scroll_sync_enabled
        });
        BehaviorTabOps::toggle(ui, state, &behavior_msgs.auto_save, |s| {
            &mut s.behavior.auto_save
        });
        if state.config.settings.settings().behavior.auto_save {
            Self::auto_save_interval(ui, state, &behavior_msgs.auto_save_interval);
        }
    }
    fn auto_save_interval(ui: &mut egui::Ui, state: &mut AppState, label: &str) {
        ui.add_space(SETTINGS_TOGGLE_SPACING);
        let original_width = ui.spacing().slider_width;
        const SETTINGS_SLIDER_WIDTH: f32 = 300.;
        ui.spacing_mut().slider_width = SETTINGS_SLIDER_WIDTH;
        crate::widgets::AlignCenter::new()
            .left(|ui| ui.label(label))
            .right(|ui| {
                let mut value = state
                    .config
                    .settings
                    .settings()
                    .behavior
                    .auto_save_interval_secs;
                let response = Self::interval_control(ui, &mut value);
                if response.changed() {
                    state
                        .config
                        .settings
                        .settings_mut()
                        .behavior
                        .auto_save_interval_secs = value;
                    let _ = state.config.try_save_settings();
                }
                response
            })
            .show(ui);
        ui.spacing_mut().slider_width = original_width;
    }
    fn interval_control(ui: &mut egui::Ui, value: &mut f64) -> egui::Response {
        let slider =
            egui::Slider::new(&mut *value, AUTO_SAVE_INTERVAL_MIN..=AUTO_SAVE_INTERVAL_MAX)
                /* WHY: Text is displayed separately */
                .show_value(false)
                .step_by(AUTO_SAVE_INTERVAL_STEP)
                .min_decimals(1)
                .max_decimals(1)
                .logarithmic(true)
                .clamping(egui::SliderClamping::Always);

        let slider_response = SettingsOps::add_styled_slider(ui, slider);

        let drag_response = ui.add(
            egui::DragValue::new(&mut *value)
                .speed(AUTO_SAVE_INTERVAL_STEP)
                .suffix("s")
                .max_decimals(1)
                .range(AUTO_SAVE_INTERVAL_MIN..=AUTO_SAVE_INTERVAL_MAX),
        );

        slider_response.union(drag_response)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auto_save_interval_slider_config_invariants() {
        assert_eq!(
            AUTO_SAVE_INTERVAL_STEP, 0.1,
            "The auto-save slider MUST increment/decrement by exactly 0.1 seconds \
             to satisfy the UI precision requirements."
        );
        assert_eq!(
            AUTO_SAVE_INTERVAL_MIN, 0.0,
            "The minimum auto-save interval MUST be 0.0 (off or immediate)."
        );
        assert_eq!(
            AUTO_SAVE_INTERVAL_MAX, 300.0,
            "The maximum auto-save interval MUST be 300.0 seconds."
        );
    }
}
