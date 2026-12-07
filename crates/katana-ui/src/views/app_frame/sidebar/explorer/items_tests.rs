use super::ExplorerSidebarItems;
use crate::app_state::{AppAction, AppState};
use crate::shell::KatanaApp;
use eframe::egui;
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
use std::sync::Arc;

const VIEWPORT: egui::Vec2 = egui::vec2(320.0, 120.0);

fn make_app() -> KatanaApp {
    KatanaApp::new(AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    ))
}

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
        events,
        ..egui::RawInput::default()
    }
}

fn render(
    ctx: &egui::Context,
    app: &mut KatanaApp,
    events: Vec<egui::Event>,
    draw: fn(&mut egui::Ui, &mut KatanaApp, egui::Id) -> Option<egui::Response>,
) -> egui::Rect {
    let mut rect = egui::Rect::NOTHING;
    let mut output = ctx.run_ui(input(events), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            rect = draw(ui, app, egui::Id::new("sidebar_test_toggle"))
                .expect("toggle response")
                .rect;
        });
    });
    output.textures_delta.clear();
    rect
}

fn click_events(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn workspace_click_records_action_and_toggle_y() {
    let ctx = egui::Context::default();
    let mut app = make_app();
    let rect = render(
        &ctx,
        &mut app,
        vec![],
        ExplorerSidebarItems::render_workspace_toggle,
    );
    assert_eq!(app.state.layout.workspace_toggle_y, rect.top());
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), true),
        ExplorerSidebarItems::render_workspace_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), false),
        ExplorerSidebarItems::render_workspace_toggle,
    );
    assert_eq!(app.pending_action, AppAction::ToggleWorkspacePanel);
}

#[test]
fn explorer_click_records_action_and_cooldown() {
    let ctx = egui::Context::default();
    let mut app = make_app();
    let rect = render(
        &ctx,
        &mut app,
        vec![],
        ExplorerSidebarItems::render_explorer_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), true),
        ExplorerSidebarItems::render_explorer_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), false),
        ExplorerSidebarItems::render_explorer_toggle,
    );
    assert_eq!(app.pending_action, AppAction::ToggleExplorer);
    assert!(ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("explorer_hover_cooldown"))
            .unwrap_or(false)
    }));
}

#[test]
fn search_click_records_action_and_closes_rail_popup() {
    let ctx = egui::Context::default();
    let mut app = make_app();
    app.state.layout.active_rail_popup = Some(crate::state::layout::RailPopup::History);
    let rect = render(
        &ctx,
        &mut app,
        vec![],
        ExplorerSidebarItems::render_search_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), true),
        ExplorerSidebarItems::render_search_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), false),
        ExplorerSidebarItems::render_search_toggle,
    );
    assert_eq!(app.pending_action, AppAction::ToggleSearchModal);
    assert_eq!(app.state.layout.active_rail_popup, None);
}

#[test]
fn settings_click_records_action() {
    let ctx = egui::Context::default();
    let mut app = make_app();
    let rect = render(
        &ctx,
        &mut app,
        vec![],
        ExplorerSidebarItems::render_settings_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), true),
        ExplorerSidebarItems::render_settings_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), false),
        ExplorerSidebarItems::render_settings_toggle,
    );
    assert_eq!(app.pending_action, AppAction::ToggleSettings);
}

#[test]
fn help_click_records_popup_action() {
    let ctx = egui::Context::default();
    let mut app = make_app();
    let rect = render(
        &ctx,
        &mut app,
        vec![],
        ExplorerSidebarItems::render_help_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), true),
        ExplorerSidebarItems::render_help_toggle,
    );
    let _ = render(
        &ctx,
        &mut app,
        click_events(rect.center(), false),
        ExplorerSidebarItems::render_help_toggle,
    );
    assert_eq!(
        app.pending_action,
        AppAction::ToggleRailPopup(crate::state::layout::RailPopup::Help)
    );
}
