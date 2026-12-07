use crate::app_state::AppAction;
use crate::state::command_palette::{
    CommandPaletteExecutePayload, CommandPaletteResultKind, CommandPaletteState,
};
use eframe::egui;

const COMMAND_PALETTE_MAX_HEIGHT: f32 = 400.0;
const COMMAND_PALETTE_MARGIN: f32 = 8.0;
const COMMAND_PALETTE_INNER_MARGIN_Y: f32 = 4.0;

fn render_result_content(
    ui: &mut egui::Ui,
    result: &crate::state::command_palette::CommandPaletteResult,
    text_color: egui::Color32,
) {
    ui.add_space(COMMAND_PALETTE_MARGIN);
    let icon = match result.kind {
        CommandPaletteResultKind::Action => crate::Icon::Action,
        CommandPaletteResultKind::File => crate::Icon::Document,
        CommandPaletteResultKind::MarkdownContent => crate::Icon::Markdown,
        CommandPaletteResultKind::RecentOrCommon => crate::Icon::Recent,
    };
    ui.visuals_mut().override_text_color = Some(text_color);
    ui.add(icon.ui_image(ui, crate::icon::IconSize::Medium));
    ui.label(
        egui::RichText::new(&result.label)
            .color(text_color)
            .strong(),
    );
    if let Some(secondary) = &result.secondary_label {
        ui.label(egui::RichText::new(secondary).color(text_color).weak());
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add_space(COMMAND_PALETTE_MARGIN);
        if let Some(shortcut) = &result.shortcut {
            crate::widgets::ShortcutWidget::new(shortcut).ui(ui);
        }
    });
}

fn render_result_row(
    ui: &mut egui::Ui,
    panel_width: f32,
    result: &crate::state::command_palette::CommandPaletteResult,
    is_selected: bool,
) -> egui::Response {
    let text_color = if is_selected {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color()
    };
    let row_height = ui.spacing().interact_size.y + COMMAND_PALETTE_INNER_MARGIN_Y * 2.0;
    ui.allocate_ui_with_layout(
        egui::vec2(panel_width, row_height),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| render_result_content(ui, result, text_color),
    )
    .response
}

fn render_result_list(
    ui: &mut egui::Ui,
    panel_width: f32,
    state: &mut CommandPaletteState,
    action: &mut AppAction,
    is_open: &mut bool,
    suppress_hover: bool,
) {
    if state.results.is_empty() {
        ui.label(
            egui::RichText::new(&crate::i18n::I18nOps::get().search.palette_no_results).weak(),
        );
        return;
    }
    for (idx, result) in state.results.iter().enumerate() {
        let is_selected = idx == state.selected_index;
        let response = render_result_row(ui, panel_width, result, is_selected);
        let row_id = ui.id().with(&result.id);
        let interact = ui.interact(response.rect, row_id, egui::Sense::click());
        if !suppress_hover && interact.hovered() {
            state.selected_index = idx;
        }
        if interact.clicked() {
            execute_payload(action, &result.execute_payload);
            *is_open = false;
        }
        if is_selected {
            response.scroll_to_me(None);
        }
    }
}

pub(super) fn render_results(
    ui: &mut egui::Ui,
    state: &mut CommandPaletteState,
    action: &mut AppAction,
    is_open: &mut bool,
    suppress_hover: bool,
) {
    /* WHY: Capture the panel width BEFORE the ScrollArea.
    This is the authoritative width of the command palette window content area. */
    let panel_width = ui.available_width();

    egui::ScrollArea::vertical()
        .max_height(COMMAND_PALETTE_MAX_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            render_result_list(ui, panel_width, state, action, is_open, suppress_hover);
        });
}

pub(super) fn execute_payload(action: &mut AppAction, payload: &CommandPaletteExecutePayload) {
    match payload {
        CommandPaletteExecutePayload::DispatchAppAction(a) => {
            *action = a.clone();
        }
        CommandPaletteExecutePayload::OpenFile(path) => {
            *action = AppAction::SelectDocument(path.clone());
        }
        CommandPaletteExecutePayload::NavigateToContent {
            path,
            line,
            byte_range,
        } => {
            *action = AppAction::SelectDocumentAndJump {
                path: path.clone(),
                line: *line,
                byte_range: byte_range.clone(),
            };
        }
    }
}
