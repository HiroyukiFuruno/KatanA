use super::types::LayoutTabOps;
use eframe::egui;
use katana_platform::{PaneOrder, SplitDirection};

pub(super) fn render_binary_selector<T, F>(
    ui: &mut egui::Ui,
    state: &mut crate::app_state::AppState,
    title: String,
    current: T,
    options: [(T, String); 2],
    set_value: F,
) where
    T: Copy + PartialEq,
    F: Fn(&mut crate::app_state::AppState, T),
{
    ui.label(title);
    crate::widgets::AlignCenter::new()
        .shrink_to_fit(true)
        .content(|ui| {
            for (value, label) in options {
                if ui
                    .add(
                        egui::Button::selectable(current == value, label).frame_when_inactive(true),
                    )
                    .clicked()
                    && current != value
                {
                    set_value(state, value);
                    let _ = state.config.try_save_settings();
                }
            }
        })
        .show(ui);
}

impl LayoutTabOps {
    pub(crate) fn render_split_direction_selector(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
    ) {
        let layout = &crate::i18n::I18nOps::get().settings.layout;
        render_binary_selector(
            ui,
            state,
            layout.split_direction.clone(),
            state.config.settings.settings().layout.split_direction,
            [
                (SplitDirection::Horizontal, layout.horizontal.clone()),
                (SplitDirection::Vertical, layout.vertical.clone()),
            ],
            |state, value| state.config.settings.settings_mut().layout.split_direction = value,
        );
    }

    pub(crate) fn render_pane_order_selector(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
    ) {
        let layout = &crate::i18n::I18nOps::get().settings.layout;
        render_binary_selector(
            ui,
            state,
            layout.pane_order.clone(),
            state.config.settings.settings().layout.pane_order,
            [
                (PaneOrder::EditorFirst, layout.editor_first.clone()),
                (PaneOrder::PreviewFirst, layout.preview_first.clone()),
            ],
            |state, value| state.config.settings.settings_mut().layout.pane_order = value,
        );
    }
}

#[cfg(test)]
#[path = "layout_selectors_tests.rs"]
mod tests;
