use super::super::types::LayoutTabOps;
use crate::app_state::AppState;
use egui_kittest::{Harness, kittest::Queryable};
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::cell::RefCell;
use std::rc::Rc;

fn build_state() -> AppState {
    AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    )
}

#[test]
fn selected_split_option_does_not_change_value() {
    let state = Rc::new(RefCell::new(build_state()));
    let state_in_ui = Rc::clone(&state);
    let mut harness = Harness::builder().build_ui(move |ui| {
        LayoutTabOps::render_split_direction_selector(ui, &mut state_in_ui.borrow_mut());
    });

    harness.step();
    let label = crate::i18n::I18nOps::get()
        .settings
        .layout
        .horizontal
        .clone();
    harness.get_by_label(&label).click();
    harness.run();

    assert_eq!(
        state
            .borrow()
            .config
            .settings
            .settings()
            .layout
            .split_direction,
        katana_platform::SplitDirection::Horizontal
    );
}

#[test]
fn pane_order_other_option_updates_value() {
    let state = Rc::new(RefCell::new(build_state()));
    let state_in_ui = Rc::clone(&state);
    let mut harness = Harness::builder().build_ui(move |ui| {
        LayoutTabOps::render_pane_order_selector(ui, &mut state_in_ui.borrow_mut());
    });

    harness.step();
    let label = crate::i18n::I18nOps::get()
        .settings
        .layout
        .preview_first
        .clone();
    harness.get_by_label(&label).click();
    harness.run();

    assert_eq!(
        state.borrow().config.settings.settings().layout.pane_order,
        katana_platform::PaneOrder::PreviewFirst
    );
}

#[test]
fn hidden_toc_does_not_render_position_selector() {
    let state = Rc::new(RefCell::new(build_state()));
    state
        .borrow_mut()
        .config
        .settings
        .settings_mut()
        .layout
        .toc_visible = false;
    let state_in_ui = Rc::clone(&state);
    let mut harness = Harness::builder().build_ui(move |ui| {
        LayoutTabOps::render_toc_position_selector(ui, &mut state_in_ui.borrow_mut());
    });

    harness.step();

    let label = crate::i18n::I18nOps::get()
        .settings
        .layout
        .toc_position
        .clone();
    assert!(harness.query_by_label(&label).is_none());
}
