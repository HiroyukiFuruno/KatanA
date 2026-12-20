use super::GroupHeader;
use super::make_app;
use crate::app::action::ActionOps;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use crate::state::document::TabGroup;
use eframe::egui;

const TEST_VIEWPORT: egui::Vec2 = egui::vec2(640.0, 240.0);

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, TEST_VIEWPORT)),
        events,
        ..egui::RawInput::default()
    }
}

pub(super) fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn show_frame(
    context: &egui::Context,
    group: &TabGroup,
    inline_rename_group: Option<String>,
    events: Vec<egui::Event>,
) -> (Option<AppAction>, egui::Rect, bool) {
    let mut action = None;
    let mut other_group_rect = egui::Rect::NOTHING;
    let mut other_group_clicked = false;
    let mut output = context.run_ui(raw_input(events), |ui| {
        crate::widgets::AlignCenter::new()
            .content(|ui| {
                GroupHeader {
                    g: group,
                    groups: std::slice::from_ref(group),
                    inline_rename_group: inline_rename_group.as_ref(),
                }
                .show(ui, &mut action);
                let other = ui.button(&crate::i18n::I18nOps::get().tab.group_name_placeholder);
                other_group_rect = other.rect;
                other_group_clicked = other.clicked();
            })
            .show(ui);
    });
    output.textures_delta.clear();
    (action, other_group_rect, other_group_clicked)
}

pub(super) fn click_input(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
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

pub(super) fn group() -> TabGroup {
    TabGroup {
        id: "group_created".to_owned(),
        name: "New group".to_owned(),
        color_hex: "#4A90D9".to_owned(),
        collapsed: false,
        members: vec!["one.md".to_owned(), "two.md".to_owned()],
    }
}

pub(super) fn popup_id(group: &TabGroup) -> egui::Id {
    egui::Id::new("group_popup").with(&group.id)
}

pub(super) fn open_inline_rename(context: &egui::Context, group: &TabGroup) -> egui::Id {
    let _ = show_frame(context, group, Some(group.id.clone()), vec![]);
    popup_id(group)
}

pub(super) fn confirm_inline_rename(
    context: &egui::Context,
    group: &TabGroup,
) -> Option<AppAction> {
    show_frame(
        context,
        group,
        Some(group.id.clone()),
        vec![
            egui::Event::Text(" confirmed".to_owned()),
            key_event(egui::Key::Enter),
        ],
    )
    .0
}

pub(super) fn app_with_inline_group(group: &TabGroup) -> KatanaApp {
    let mut app = make_app();
    app.state.document.tab_groups.push(group.clone());
    app.state.layout.inline_rename_group = Some(group.id.clone());
    app
}

pub(super) fn process_finish_action(
    context: &egui::Context,
    group: &TabGroup,
    action: Option<AppAction>,
) -> KatanaApp {
    let mut app = app_with_inline_group(group);
    app.process_action(
        context,
        action.expect("Enter should emit the finish action"),
    );
    app
}

pub(super) fn process_empty_finish(context: &egui::Context, app: &mut KatanaApp, group_id: String) {
    app.process_action(
        context,
        AppAction::FinishInlineRename {
            group_id,
            new_identity: None,
        },
    );
}

pub(super) fn cancel_inline_rename(
    context: &egui::Context,
    group: &TabGroup,
) -> (Option<AppAction>, egui::Rect) {
    let (action, other_group_rect, _) = show_frame(
        context,
        group,
        Some(group.id.clone()),
        vec![
            egui::Event::Text(" discarded".to_owned()),
            key_event(egui::Key::Escape),
        ],
    );
    (action, other_group_rect)
}

pub(super) fn click_other_group(
    context: &egui::Context,
    group: &TabGroup,
    rect: egui::Rect,
) -> bool {
    let _ = show_frame(context, group, None, click_input(rect.center(), true));
    show_frame(context, group, None, click_input(rect.center(), false)).2
}

pub(super) fn close_rename_from_outside(
    context: &egui::Context,
    group: &TabGroup,
    outside: egui::Pos2,
) {
    for pressed in [true, false] {
        let _ = show_frame(
            context,
            group,
            Some(group.id.clone()),
            click_input(outside, pressed),
        );
    }
}
