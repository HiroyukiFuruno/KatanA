use super::params::SearchParamsRef;
use crate::icon::{Icon, IconSize};
use eframe::egui;

pub(super) fn render_controls(
    ui: &mut egui::Ui,
    params: &mut SearchParamsRef<'_>,
    has_toggles: bool,
    query_empty: bool,
    changed: &mut bool,
) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if has_toggles {
                render_toggles(ui, params, changed);
            }
            if !query_empty {
                render_clear(ui, params, changed);
            }
        },
    );
}

fn render_toggles(ui: &mut egui::Ui, params: &mut SearchParamsRef<'_>, changed: &mut bool) {
    let Some((match_case, match_word, use_regex)) = params.toggles() else {
        return;
    };
    let messages = &crate::i18n::I18nOps::get().search;
    render(
        ui,
        Icon::MatchCase,
        match_case,
        changed,
        &messages.match_case,
    );
    render(
        ui,
        Icon::WholeWord,
        match_word,
        changed,
        &messages.match_word,
    );
    render(ui, Icon::UseRegex, use_regex, changed, &messages.use_regex);
}

fn render_clear(ui: &mut egui::Ui, params: &mut SearchParamsRef<'_>, changed: &mut bool) {
    let response = ui.add(Icon::Close.button(ui, IconSize::Small));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::accesskit::Role::Button,
            ui.is_enabled(),
            crate::i18n::I18nOps::get()
                .preview
                .spreadsheet_filter
                .clear
                .clone(),
        )
    });
    if response.clicked() {
        params.query_mut().clear();
        *changed = true;
    }
}

pub(super) fn render(
    ui: &mut egui::Ui,
    icon: Icon,
    is_active: &mut bool,
    changed: &mut bool,
    label: &str,
) {
    let response = ui.add(icon.selected_button(ui, IconSize::Small, *is_active));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, ui.is_enabled(), label)
    });
    if response.clicked() {
        *is_active = !*is_active;
        *changed = true;
    }
}
