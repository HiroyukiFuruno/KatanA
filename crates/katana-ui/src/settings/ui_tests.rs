use super::*;
use crate::app_state::SettingsTab;
use crate::preview_pane::PreviewPane;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use katana_core::ai::AiProviderRegistry;
use katana_core::plugin::PluginRegistry;
use std::{cell::RefCell, rc::Rc};

const SETTINGS_TAB_KEYS: [&str; 9] = [
    "theme",
    "icon",
    "font",
    "layout",
    "workspace",
    "updates",
    "behavior",
    "shortcuts",
    "linter",
];

#[test]
fn advanced_settings_table_is_rendered() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1024.0, 768.0))
        .build_ui(|ui| {
            let mut state = crate::app_state::AppState::new(
                AiProviderRegistry::new(),
                PluginRegistry::new(),
                katana_platform::SettingsService::default(),
                std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
            );

            state.layout.show_settings = true;
            state.config.active_settings_tab = SettingsTab::Icons;

            ui.data_mut(|d| d.insert_temp(egui::Id::new("icons_advanced_is_open"), true));

            let mut preview_pane = PreviewPane::default();
            SettingsWindow::new(&mut state, &mut preview_pane).show(ui.ctx());
        });

    harness.run_steps(10);

    assert!(has_any_label(
        &harness,
        &[
            "Advanced Settings",
            "\u{9ad8}\u{5ea6}\u{306a}\u{8a2d}\u{5b9a}"
        ]
    ));
    assert!(has_any_label(
        &harness,
        &["Vendor", "\u{30d9}\u{30f3}\u{30c0}\u{30fc}"]
    ));
}

#[test]
fn settings_tree_renders_all_appearance_and_system_tabs() {
    let state = Rc::new(RefCell::new(crate::app_state::AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    )));
    let state_in_ui = Rc::clone(&state);
    let mut harness = Harness::builder().build_ui(move |ui| {
        super::settings_tree::render_settings_tree(ui, &mut state_in_ui.borrow_mut());
    });

    harness.run_steps(1);
    let settings = &crate::i18n::I18nOps::get().settings;
    assert_settings_tree_tabs(&harness, settings);
    click_settings_tab(
        &mut harness,
        &state,
        settings.tab_name("layout"),
        SettingsTab::Layout,
    );
    click_settings_tab(
        &mut harness,
        &state,
        settings.tab_name("workspace"),
        SettingsTab::Workspace,
    );
    click_settings_tab(
        &mut harness,
        &state,
        settings.tab_name("shortcuts"),
        SettingsTab::Shortcuts,
    );
}

fn assert_settings_tree_tabs(harness: &Harness<'_>, settings: &crate::i18n::SettingsMessages) {
    for key in SETTINGS_TAB_KEYS {
        harness.get_by_label(&settings.tab_name(key));
    }
}

fn click_settings_tab(
    harness: &mut Harness<'_>,
    state: &Rc<RefCell<crate::app_state::AppState>>,
    label: String,
    expected: SettingsTab,
) {
    harness.get_by_label(&label).click();
    harness.run();
    assert_eq!(state.borrow().config.active_settings_tab, expected);
}

fn has_any_label(harness: &Harness<'_>, labels: &[&str]) -> bool {
    labels
        .iter()
        .any(|label| harness.query_by_label(label).is_some())
}
