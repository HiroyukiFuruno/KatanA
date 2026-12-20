use crate::app_state::AppAction;

use eframe::egui;

#[path = "workspace_toggle_view.rs"]
mod workspace_toggle_view;
const MIN_AVAILABLE_WIDTH: f32 = 10.0;

pub(crate) struct WorkspaceToggleModal<'a> {
    pub title: &'a str,
    pub paths: &'a [String],
    pub current_root: Option<String>,
    pub action: &'a mut AppAction,
    pub is_open: &'a mut bool,
    pub is_history: bool,
    pub pos_y: f32,
}

impl<'a> WorkspaceToggleModal<'a> {
    pub fn new(
        title: &'a str,
        paths: &'a [String],
        current_root: Option<String>,
        action: &'a mut AppAction,
        is_open: &'a mut bool,
        is_history: bool,
        pos_y: f32,
    ) -> Self {
        Self {
            title,
            paths,
            current_root,
            action,
            is_open,
            is_history,
            pos_y,
        }
    }

    pub fn show(self, ctx: &egui::Context) {
        render(self, ctx);
    }

    fn render_history_open_workspace_btn(
        ui: &mut egui::Ui,
        action: &mut AppAction,
        close_modal: &mut bool,
    ) {
        if ui
            .button(crate::i18n::I18nOps::get().menu.open_workspace.clone())
            .clicked()
            && let Some(path) = crate::shell_ui::ShellUiOps::open_folder_dialog()
        {
            *action = AppAction::OpenWorkspace(path);
            *close_modal = true;
        }
    }

    fn render_history_item(
        ui: &mut egui::Ui,
        path: &str,
        action: &mut AppAction,
        close_modal: &mut bool,
        is_history: bool,
    ) {
        let remove_width =
            crate::icon::IconSize::Small.to_vec2().x + ui.spacing().button_padding.x * 2.0;
        let width = (ui.available_width() - remove_width - ui.spacing().item_spacing.x)
            .max(MIN_AVAILABLE_WIDTH);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                Self::render_workspace_name(ui, path, width, action, close_modal);
                Self::render_workspace_remove(ui, path, is_history, action);
            },
        );
    }

    fn render_workspace_name(
        ui: &mut egui::Ui,
        path: &str,
        width: f32,
        action: &mut AppAction,
        close_modal: &mut bool,
    ) {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or(path);
            if ui
                .add(egui::Button::new(name).frame(false).truncate())
                .on_hover_text(path)
                .clicked()
            {
                *action = AppAction::OpenWorkspace(std::path::PathBuf::from(path));
                *close_modal = true;
            }
        });
    }

    fn render_workspace_remove(
        ui: &mut egui::Ui,
        path: &str,
        is_history: bool,
        action: &mut AppAction,
    ) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(crate::Icon::Remove.button(ui, crate::icon::IconSize::Small))
                .on_hover_text(crate::i18n::I18nOps::get().action.remove_workspace.clone())
                .clicked()
            {
                *action = if is_history {
                    AppAction::RemoveWorkspaceHistory(path.to_string())
                } else {
                    AppAction::RemoveWorkspace(path.to_string())
                };
            }
        });
    }
}

const MAX_WIDTH: f32 = 400.0;
const DEFAULT_POS_X: f32 = 60.0;

fn render(mut modal: WorkspaceToggleModal<'_>, ctx: &egui::Context) {
    if !*modal.is_open {
        return;
    }
    let mut close_modal = false;
    let mut open = *modal.is_open;
    let response = egui::Window::new(modal.title)
        .id(egui::Id::new("workspace_toggle_modal"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(MAX_WIDTH)
        .default_pos([DEFAULT_POS_X, modal.pos_y])
        .show(ctx, |ui| {
            workspace_toggle_view::render_body(ui, &mut modal, &mut close_modal)
        });
    if response.is_some_and(|result| result.response.clicked_elsewhere())
        || ctx.input(|input| input.key_pressed(egui::Key::Escape))
    {
        close_modal = true;
    }
    if !open || close_modal {
        *modal.is_open = false;
    }
}
