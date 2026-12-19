use super::GroupHeader;
use crate::app_state::AppAction;
use eframe::egui;
#[path = "group_header_test_fixtures.rs"]
mod group_header_test_fixtures;
use crate::app::action::ActionOps;
use crate::app_state::AppState;
use crate::shell::KatanaApp;
use group_header_test_fixtures::*;
use std::sync::Arc;

pub(super) fn make_app() -> KatanaApp {
    let mut state = AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::new(Box::new(katana_platform::InMemoryRepository)),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

#[test]
fn inline_rename_keeps_focus_until_enter_and_then_closes() {
    let context = egui::Context::default();
    let group = group();
    let popup_id = open_inline_rename(&context, &group);
    assert!(egui::Popup::is_id_open(&context, popup_id));

    let action = confirm_inline_rename(&context, &group);
    assert_eq!(
        action.as_ref(),
        Some(&AppAction::FinishInlineRename {
            group_id: group.id.clone(),
            new_identity: Some(("New group confirmed".to_owned(), group.color_hex.clone())),
        })
    );
    assert!(egui::Popup::is_id_open(&context, popup_id));

    let mut app = process_finish_action(&context, &group, action);
    assert!(!egui::Popup::is_id_open(&context, popup_id));
    assert_eq!(app.state.document.tab_groups[0].name, "New group confirmed");
    assert_eq!(app.state.layout.inline_rename_group, None);

    app.state.layout.inline_rename_group = Some("other_group".to_owned());
    process_empty_finish(&context, &mut app, group.id);
    assert_eq!(
        app.state.layout.inline_rename_group.as_deref(),
        Some("other_group")
    );
}

#[test]
fn escape_cancels_draft_and_group_interaction_works_after_popup_closes() {
    let context = egui::Context::default();
    let group = group();
    let popup_id = open_inline_rename(&context, &group);
    let (action, other_group_rect) = cancel_inline_rename(&context, &group);
    assert_eq!(
        action.clone(),
        Some(AppAction::FinishInlineRename {
            group_id: group.id.clone(),
            new_identity: None,
        })
    );
    assert!(!egui::Popup::is_id_open(&context, popup_id));
    let mut app = app_with_inline_group(&group);
    app.process_action(&context, action.expect("Escape emits cancellation"));
    assert_eq!(app.state.layout.inline_rename_group, None);
    assert_eq!(app.state.document.tab_groups[0].name, group.name);

    let clicked = click_other_group(&context, &group, other_group_rect);
    assert!(
        clicked,
        "another group remains clickable after rename cancellation"
    );
}

#[test]
fn outside_click_closes_rename_and_next_group_click_is_delivered() {
    let context = egui::Context::default();
    let group = group();
    let popup_id = open_inline_rename(&context, &group);
    assert!(egui::Popup::is_id_open(&context, popup_id));

    let outside = egui::pos2(600.0, 220.0);
    close_rename_from_outside(&context, &group, outside);
    assert!(!egui::Popup::is_id_open(&context, popup_id));
    let (action, _, _) = show_frame(&context, &group, Some(group.id.clone()), vec![]);
    assert_eq!(
        action,
        Some(AppAction::FinishInlineRename {
            group_id: group.id.clone(),
            new_identity: None,
        })
    );

    let (_, target, _) = show_frame(&context, &group, None, vec![]);
    let _ = show_frame(&context, &group, None, click_input(target.center(), true));
    let (_, _, clicked) = show_frame(&context, &group, None, click_input(target.center(), false));
    assert!(clicked, "tab-group interaction resumes after outside-close");
}

#[test]
fn removing_the_final_group_member_clears_its_inline_rename() {
    let context = egui::Context::default();
    let mut app = make_app();
    let mut group = group();
    let member = std::path::PathBuf::from("notes.md");
    group.members = vec![member.to_string_lossy().into_owned()];
    app.state.layout.inline_rename_group = Some(group.id.clone());
    app.state.document.tab_groups.push(group);
    app.process_action(&context, AppAction::RemoveTabFromGroup(member));
    assert!(app.state.document.tab_groups.is_empty());
    assert_eq!(app.state.layout.inline_rename_group, None);
}
