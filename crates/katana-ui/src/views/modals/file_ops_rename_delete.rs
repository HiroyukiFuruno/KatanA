use std::path::PathBuf;

const RENAME_INPUT_WIDTH: f32 = 200.0;
const RENAME_BUTTON_SPACING: f32 = 8.0;

pub(crate) struct RenameModal<'a> {
    pub modal_data: &'a mut (PathBuf, String),
    pub pending_action: &'a mut crate::app_state::AppAction,
}

impl<'a> RenameModal<'a> {
    pub fn new(
        modal_data: &'a mut (PathBuf, String),
        pending_action: &'a mut crate::app_state::AppAction,
    ) -> Self {
        Self {
            modal_data,
            pending_action,
        }
    }

    pub fn show(self, ctx: &egui::Context) -> bool {
        let (target_path, new_name) = self.modal_data;
        let pending_action = self.pending_action;
        let mut close = false;
        let mut do_rename = false;

        let mut is_open = true;
        egui::Window::new(crate::i18n::I18nOps::get().dialog.rename_title.clone())
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .max_width({
                const MAX_MODAL_WIDTH: f32 = 300.0;
                MAX_MODAL_WIDTH
            })
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                Self::render_input(ui, new_name, &mut do_rename);
                ui.add_space(RENAME_BUTTON_SPACING);
                Self::render_buttons(ui, &mut close, &mut do_rename);
            });

        if do_rename && !new_name.is_empty() {
            Self::schedule_rename(target_path, new_name, pending_action);
            close = true;
        }
        close || !is_open
    }
    fn schedule_rename(
        target_path: &std::path::Path,
        new_name: &str,
        pending_action: &mut crate::app_state::AppAction,
    ) {
        if let Some(parent) = target_path.parent() {
            let new_path = parent.join(new_name);
            *pending_action = crate::app_state::AppAction::RenameFsNode {
                target_path: target_path.to_path_buf(),
                new_path,
            };
        }
    }

    fn render_input(ui: &mut egui::Ui, new_name: &mut String, do_rename: &mut bool) {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(new_name)
                        .hint_text(&crate::i18n::I18nOps::get().dialog.new_name_hint)
                        .desired_width(RENAME_INPUT_WIDTH),
                );
                response.request_focus();
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    *do_rename = true;
                }
            })
            .show(ui);
    }

    fn render_buttons(ui: &mut egui::Ui, close: &mut bool, do_rename: &mut bool) {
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
                        *do_rename = true;
                    }
                });
            })
            .show(ui);
    }
}

pub(crate) struct DeleteModal<'a> {
    pub target_path: &'a PathBuf,
    pub pending_action: &'a mut crate::app_state::AppAction,
}

impl<'a> DeleteModal<'a> {
    pub fn new(
        target_path: &'a PathBuf,
        pending_action: &'a mut crate::app_state::AppAction,
    ) -> Self {
        Self {
            target_path,
            pending_action,
        }
    }

    pub fn show(self, ctx: &egui::Context) -> bool {
        let target_path = self.target_path;
        let pending_action = self.pending_action;
        let mut close = false;

        /* WHY: default_width is only a hint and the window expands when the label text
        is long. max_width is a hard constraint that prevents the dialog from growing
        beyond 300 px; the label inside uses wrap=true (egui default) so text folds
        within the constrained width rather than being clipped. */
        const DELETE_MODAL_WIDTH: f32 = 300.0;
        let mut is_open = true;
        egui::Window::new(crate::i18n::I18nOps::get().dialog.delete_title.clone())
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .max_width(DELETE_MODAL_WIDTH)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                Self::render_content(ui, target_path, pending_action, &mut close)
            });

        if !is_open {
            close = true;
        }
        close
    }

    fn render_content(
        ui: &mut egui::Ui,
        target_path: &std::path::Path,
        pending_action: &mut crate::app_state::AppAction,
        close: &mut bool,
    ) {
        Self::render_message(ui, target_path);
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
                    let button = egui::Button::new(
                        egui::RichText::new(crate::i18n::I18nOps::get().action.delete.clone())
                            .color(ui.visuals().error_fg_color),
                    );
                    if ui.add(button).clicked() {
                        *pending_action = crate::app_state::AppAction::DeleteFsNode {
                            target_path: target_path.to_path_buf(),
                        };
                        *close = true;
                    }
                });
            })
            .show(ui);
    }

    fn render_message(ui: &mut egui::Ui, target_path: &std::path::Path) {
        let name = target_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?");
        ui.label(crate::i18n::I18nOps::tf(
            &crate::i18n::I18nOps::get().dialog.delete_confirm_msg,
            &[("name", name)],
        ));
        ui.add_space(RENAME_BUTTON_SPACING);
    }
}
