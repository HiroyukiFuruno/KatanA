use crate::app_state::AppAction;
use crate::state::command_palette::{CommandPaletteProvider, CommandPaletteState};
use eframe::egui;

#[path = "command_palette_view.rs"]
mod command_palette_view;

const WIDTH: f32 = 600.0;
const DEFAULT_HEIGHT: f32 = 600.0;
fn render(
    ctx: &egui::Context,
    state: &mut CommandPaletteState,
    workspace: Option<&katana_core::workspace::Workspace>,
    action: &mut AppAction,
    providers: &[Box<dyn CommandPaletteProvider>],
    operation_context: Option<(u64, crate::state::document::ViewMode)>,
) {
    if !state.is_open {
        return;
    }
    let mut is_open = state.is_open;
    egui::Window::new(crate::i18n::I18nOps::get().menu.command_palette.clone())
        .title_bar(false)
        .collapsible(false)
        .resizable(true)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 100.0])
        .default_size([WIDTH, DEFAULT_HEIGHT])
        .show(ctx, |ui| {
            command_palette_view::render_body(
                ui,
                state,
                workspace,
                action,
                providers,
                operation_context,
                &mut is_open,
            )
        });
    state.is_open = is_open;
}

pub(crate) struct CommandPaletteModal<'a> {
    pub state: &'a mut CommandPaletteState,
    pub workspace: Option<&'a katana_core::workspace::Workspace>,
    pub action: &'a mut AppAction,
    pub providers: &'a [Box<dyn CommandPaletteProvider>],
    operation_context: Option<(u64, crate::state::document::ViewMode)>,
}

impl<'a> CommandPaletteModal<'a> {
    pub fn new(
        state: &'a mut CommandPaletteState,
        workspace: Option<&'a katana_core::workspace::Workspace>,
        action: &'a mut AppAction,
        providers: &'a [Box<dyn CommandPaletteProvider>],
    ) -> Self {
        Self {
            state,
            workspace,
            action,
            providers,
            operation_context: None,
        }
    }

    pub(crate) fn with_operation_context(
        mut self,
        context: (u64, crate::state::document::ViewMode),
    ) -> Self {
        self.operation_context = Some(context);
        self
    }

    pub fn show(self, ctx: &egui::Context) {
        render(
            ctx,
            self.state,
            self.workspace,
            self.action,
            self.providers,
            self.operation_context,
        );
    }
}

#[cfg(test)]
use crate::state::command_palette::{CommandPaletteExecutePayload, CommandPaletteResult};
#[cfg(test)]
use command_palette_view::command_palette_data::command_result_visible_in_normal_palette;
#[cfg(test)]
include!("command_palette_tests.rs");
