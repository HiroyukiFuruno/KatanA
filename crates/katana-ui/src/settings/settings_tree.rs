use super::types::*;
use crate::app_state::SettingsTab;
use eframe::egui;

const APPEARANCE_TABS: [(SettingsTab, &str); 4] = [
    (SettingsTab::Theme, "theme"),
    (SettingsTab::Icons, "icon"),
    (SettingsTab::Font, "font"),
    (SettingsTab::Layout, "layout"),
];
const SYSTEM_TABS: [(SettingsTab, &str); 5] = [
    (SettingsTab::Workspace, "workspace"),
    (SettingsTab::Updates, "updates"),
    (SettingsTab::Behavior, "behavior"),
    (SettingsTab::Shortcuts, "shortcuts"),
    (SettingsTab::Linter, "linter"),
];

pub(super) fn render_settings_tree(ui: &mut egui::Ui, state: &mut crate::app_state::AppState) {
    let settings_msgs = &crate::i18n::I18nOps::get().settings;
    render_settings_group(
        ui,
        state,
        settings_msgs,
        "settings_grp_appearance",
        "group_appearance",
        "Appearance",
        &APPEARANCE_TABS,
    );
    ui.add_space(SETTINGS_GROUP_SPACING);
    render_settings_group(
        ui,
        state,
        settings_msgs,
        "settings_grp_system",
        "group_system",
        "System",
        &SYSTEM_TABS,
    );
}

fn render_settings_group(
    ui: &mut egui::Ui,
    state: &mut crate::app_state::AppState,
    settings_msgs: &crate::i18n::SettingsMessages,
    id: &str,
    title_key: &str,
    fallback_title: &str,
    tab_specs: &[(SettingsTab, &str)],
) {
    let title = settings_msgs
        .tabs
        .iter()
        .find(|tab| tab.key == title_key)
        .map(|tab| tab.name.clone())
        .unwrap_or_else(|| fallback_title.to_string());
    render_settings_accordion(ui, state, id, title, settings_msgs, tab_specs);
}

fn render_settings_accordion(
    ui: &mut egui::Ui,
    state: &mut crate::app_state::AppState,
    id: &str,
    title: String,
    settings_msgs: &crate::i18n::SettingsMessages,
    tabs: &[(SettingsTab, &str)],
) {
    let force_open = state.config.settings_tree_force_open;
    let show_vertical_line = state
        .config
        .settings
        .settings()
        .layout
        .accordion_vertical_line;
    crate::widgets::Accordion::new(
        id,
        egui::RichText::new(title)
            .strong()
            .size(SETTINGS_HEADER_FONT_SIZE),
        |ui| {
            for (tab, key) in tabs {
                show_tab_button(
                    ui,
                    &mut state.config.active_settings_tab,
                    *tab,
                    settings_msgs.tab_name(key),
                );
            }
        },
    )
    .default_open(true)
    .open(force_open)
    .show_vertical_line(show_vertical_line)
    .show(ui);
}

fn show_tab_button(
    ui: &mut egui::Ui,
    active: &mut SettingsTab,
    tab: SettingsTab,
    label: impl Into<String>,
) {
    let selected = *active == tab;
    let fill = if selected {
        ui.visuals().selection.bg_fill
    } else {
        crate::theme_bridge::TRANSPARENT
    };
    if ui
        .add(
            egui::Button::selectable(selected, label.into())
                .frame_when_inactive(true)
                .fill(fill),
        )
        .clicked()
    {
        *active = tab;
    }
}
