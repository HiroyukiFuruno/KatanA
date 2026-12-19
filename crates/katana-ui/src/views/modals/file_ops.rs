use std::path::{Path, PathBuf};

const INPUT_WIDTH: f32 = 200.0;
const EXTENSION_WIDTH: f32 = 80.0;
const BUTTON_SPACING: f32 = 8.0;

fn resolve_actual_name(name: &str, selected_ext: &Option<String>, is_dir: bool) -> String {
    if is_dir {
        return name.to_string();
    }
    let Some(ext) = selected_ext else {
        return name.to_string();
    };
    if name.ends_with(&format!(".{}", ext)) {
        name.to_string()
    } else {
        format!("{}.{}", name, ext)
    }
}

pub(crate) struct CreateFsNodeModal<'a> {
    pub modal_data: &'a mut (PathBuf, String, Option<String>, bool),
    pub visible_extensions: &'a [String],
    pub pending_action: &'a mut crate::app_state::AppAction,
}

impl<'a> CreateFsNodeModal<'a> {
    pub fn new(
        modal_data: &'a mut (PathBuf, String, Option<String>, bool),
        visible_extensions: &'a [String],
        pending_action: &'a mut crate::app_state::AppAction,
    ) -> Self {
        Self {
            modal_data,
            visible_extensions,
            pending_action,
        }
    }

    pub fn show(mut self, ctx: &egui::Context) -> bool {
        let mut close = false;
        let mut do_create = false;
        let mut is_open = true;
        egui::Window::new(Self::title(self.modal_data.3))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .max_width({
                const MAX_MODAL_WIDTH: f32 = 300.0;
                MAX_MODAL_WIDTH
            })
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| self.render_window(ui, &mut close, &mut do_create));

        if !is_open {
            close = true;
        }

        if do_create {
            let (parent_dir, name, selected_ext, is_dir) = self.modal_data;
            close |=
                Self::apply_create(parent_dir, name, selected_ext, *is_dir, self.pending_action);
        }

        close
    }

    fn render_window(&mut self, ui: &mut egui::Ui, close: &mut bool, do_create: &mut bool) {
        let (_, name, selected_ext, is_dir) = &mut *self.modal_data;
        Self::render_input(
            ui,
            name,
            selected_ext,
            *is_dir,
            self.visible_extensions,
            do_create,
        );
        ui.add_space(BUTTON_SPACING);
        Self::render_buttons(ui, close, do_create);
    }

    fn title(is_dir: bool) -> String {
        if is_dir {
            crate::i18n::I18nOps::get()
                .dialog
                .new_directory_title
                .clone()
        } else {
            crate::i18n::I18nOps::get().dialog.new_file_title.clone()
        }
    }

    fn render_input(
        ui: &mut egui::Ui,
        name: &mut String,
        selected_ext: &mut Option<String>,
        is_dir: bool,
        visible_extensions: &[String],
        do_create: &mut bool,
    ) {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(name)
                        .hint_text(&crate::i18n::I18nOps::get().dialog.name_hint)
                        .desired_width(INPUT_WIDTH),
                );
                response.request_focus();
                if !is_dir && let Some(ext) = selected_ext {
                    Self::render_extension_picker(ui, ext, visible_extensions);
                }
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    *do_create = true;
                }
            })
            .show(ui);
    }

    fn render_extension_picker(ui: &mut egui::Ui, ext: &mut String, options: &[String]) {
        crate::widgets::StyledComboBox::new("new_file_ext", ext.as_str())
            .width(EXTENSION_WIDTH)
            .show(ui, |ui| {
                for option in options {
                    if ui
                        .add(
                            egui::Button::selectable(*ext == *option, option.clone())
                                .frame_when_inactive(true),
                        )
                        .clicked()
                    {
                        *ext = option.clone();
                    }
                }
            });
    }

    fn render_buttons(ui: &mut egui::Ui, close: &mut bool, do_create: &mut bool) {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                if ui
                    .button(crate::i18n::I18nOps::get().action.cancel.clone())
                    .clicked()
                {
                    *close = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(crate::i18n::I18nOps::get().action.save.clone())
                        .clicked()
                    {
                        *do_create = true;
                    }
                });
            })
            .show(ui);
    }

    fn apply_create(
        parent_dir: &Path,
        name: &str,
        selected_ext: &Option<String>,
        is_dir: bool,
        pending_action: &mut crate::app_state::AppAction,
    ) -> bool {
        if name.is_empty() {
            return false;
        }
        *pending_action = crate::app_state::AppAction::CreateFsNode {
            target_path: parent_dir.join(resolve_actual_name(name, selected_ext, is_dir)),
            is_dir,
            parent_dir: parent_dir.to_path_buf(),
        };
        true
    }
}

pub(crate) use super::file_ops_move::MoveModal;
pub(crate) use super::file_ops_rename_delete::{DeleteModal, RenameModal};
