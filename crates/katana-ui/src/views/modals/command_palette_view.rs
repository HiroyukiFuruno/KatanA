use crate::app_state::AppAction;
use crate::state::command_palette::{CommandPaletteProvider, CommandPaletteState};
use eframe::egui;
#[path = "command_palette_data.rs"]
pub(super) mod command_palette_data;

const MARGIN: f32 = 8.0;
const HINT_OPACITY: f32 = 0.4;
const PREFIX_OPACITY: f32 = 0.0;

pub(super) fn render_body(
    ui: &mut egui::Ui,
    state: &mut CommandPaletteState,
    workspace: Option<&katana_core::workspace::Workspace>,
    action: &mut AppAction,
    providers: &[Box<dyn CommandPaletteProvider>],
    operation_context: Option<(u64, crate::state::document::ViewMode)>,
    is_open: &mut bool,
) {
    ui.set_max_width(super::WIDTH);
    let response = render_query(ui, state);
    render_hint(ui, state, &response);
    command_palette_data::refresh_results(
        state,
        workspace,
        providers,
        operation_context,
        response.changed(),
    );
    let consumed =
        super::super::command_palette_keyboard::handle_key_input(ui, state, action, is_open);
    ui.separator();
    super::super::command_palette_results::render_results(ui, state, action, is_open, consumed);
}

fn render_query(ui: &mut egui::Ui, state: &mut CommandPaletteState) -> egui::Response {
    let mut output = egui::TextEdit::singleline(&mut state.current_query)
        .desired_width(f32::INFINITY)
        .margin(egui::vec2(MARGIN, MARGIN))
        .show(ui);
    let response = output.response.response;
    response.widget_info(|| {
        egui::WidgetInfo::text_edit(
            ui.is_enabled(),
            state.current_query.clone(),
            state.current_query.clone(),
            crate::i18n::I18nOps::get()
                .search
                .palette_query_hint
                .clone(),
        )
    });
    if !response.has_focus() {
        response.request_focus();
    }
    if state.request_cursor_eof && response.has_focus() {
        let cursor = egui::text::CCursor::new(state.current_query.chars().count());
        output
            .state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(cursor)));
        output.state.store(ui.ctx(), response.id);
        state.request_cursor_eof = false;
    }
    response
}

fn render_hint(ui: &mut egui::Ui, state: &CommandPaletteState, response: &egui::Response) {
    let action_mode = state.current_query == "> " || state.current_query == ">";
    if !state.current_query.is_empty() && !action_mode {
        return;
    }
    let text = if action_mode {
        crate::i18n::I18nOps::get()
            .search
            .palette_action_query_hint
            .clone()
    } else {
        crate::i18n::I18nOps::get()
            .search
            .palette_query_hint
            .clone()
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut pos = response.rect.left_center();
    pos.x += MARGIN;
    pos.x += hint_prefix_width(ui, state, action_mode, &font);
    let color = ui.visuals().text_color().gamma_multiply(HINT_OPACITY);
    let galley = ui.painter().layout_no_wrap(text, font, color);
    ui.painter().galley(
        pos - egui::vec2(0.0, galley.size().y / 2.0),
        galley,
        ui.visuals().text_color(),
    );
}

fn hint_prefix_width(
    ui: &egui::Ui,
    state: &CommandPaletteState,
    action_mode: bool,
    font: &egui::FontId,
) -> f32 {
    if !action_mode {
        return 0.0;
    }
    ui.painter()
        .layout_no_wrap(
            state.current_query.clone(),
            font.clone(),
            ui.visuals().window_fill().gamma_multiply(PREFIX_OPACITY),
        )
        .size()
        .x
}
