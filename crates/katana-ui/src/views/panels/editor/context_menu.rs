use crate::app_action::MarkdownAuthoringOp;
use crate::app_state::AppAction;
use crate::widgets::MenuButtonOps;
use eframe::egui;

pub(crate) struct EditorContextMenu;

impl EditorContextMenu {
    pub(crate) fn render(
        response: &egui::Response,
        action: &mut AppAction,
        path: &std::path::Path,
        editable: bool,
        cursor_range: Option<egui::text::CCursorRange>,
    ) {
        let has_selection = cursor_range.is_some_and(|r| r.primary.index != r.secondary.index);
        response.context_menu(|ui| {
            Self::render_save_actions(ui, action, path, editable);
            Self::render_authoring_menus(ui, action, has_selection);
        });
    }

    fn render_save_actions(
        ui: &mut egui::Ui,
        action: &mut AppAction,
        path: &std::path::Path,
        editable: bool,
    ) {
        let i18n = crate::i18n::I18nOps::get();
        if ui.button(i18n.action.save.as_str()).clicked() {
            *action = AppAction::SaveDocument;
            ui.close();
        }
        if Self::should_offer_markdown_format(path, editable)
            && ui
                .button(i18n.action.format_markdown_file.clone())
                .clicked()
        {
            *action = AppAction::FormatMarkdownFile(path.to_path_buf());
            ui.close();
        }
    }

    fn render_authoring_menus(ui: &mut egui::Ui, action: &mut AppAction, has_selection: bool) {
        let i18n = crate::i18n::I18nOps::get();
        ui.separator();
        MenuButtonOps::show(ui, i18n.settings.shortcuts.edit.clone(), |ui| {
            Self::render_inline(ui, action, has_selection);
            ui.separator();
            Self::render_structure(ui, action);
            ui.separator();
            Self::render_insert(ui, action);
        });
        MenuButtonOps::show(
            ui,
            i18n.settings.behavior.ingest_section_title.clone(),
            |ui| {
                super::context_menu_image_ingest::EditorContextMenuImageIngestOps::render(
                    ui, action,
                );
            },
        );
    }

    pub(super) fn close_after_action(ui: &mut egui::Ui, action: &mut AppAction, next: AppAction) {
        *action = next;
        ui.close();
    }

    fn render_inline(ui: &mut egui::Ui, action: &mut AppAction, has_selection: bool) {
        let s = &crate::i18n::I18nOps::get().search;
        for (label, op) in [
            (&s.command_author_bold, MarkdownAuthoringOp::Bold),
            (&s.command_author_italic, MarkdownAuthoringOp::Italic),
            (
                &s.command_author_strikethrough,
                MarkdownAuthoringOp::Strikethrough,
            ),
            (
                &s.command_author_inline_code,
                MarkdownAuthoringOp::InlineCode,
            ),
        ] {
            Self::author_button(ui, action, label, op, has_selection);
        }
    }

    fn render_structure(ui: &mut egui::Ui, action: &mut AppAction) {
        Self::render_headings(ui, action);
        ui.separator();
        Self::render_blocks(ui, action);
    }

    fn render_headings(ui: &mut egui::Ui, action: &mut AppAction) {
        let s = &crate::i18n::I18nOps::get().search;
        for (label, op) in [
            (&s.command_author_heading1, MarkdownAuthoringOp::Heading1),
            (&s.command_author_heading2, MarkdownAuthoringOp::Heading2),
            (&s.command_author_heading3, MarkdownAuthoringOp::Heading3),
        ] {
            Self::author_button(ui, action, label, op, true);
        }
    }

    fn render_blocks(ui: &mut egui::Ui, action: &mut AppAction) {
        Self::render_block_buttons(ui, action);
        let s = &crate::i18n::I18nOps::get().search;
        MenuButtonOps::show(ui, &s.command_author_code_block, |ui| {
            super::code_block_menu::CodeBlockMenuOps::show(ui, action);
        });
        Self::author_button(
            ui,
            action,
            &s.command_author_horizontal_rule,
            MarkdownAuthoringOp::HorizontalRule,
            true,
        );
    }

    fn render_block_buttons(ui: &mut egui::Ui, action: &mut AppAction) {
        let s = &crate::i18n::I18nOps::get().search;
        for (label, op) in [
            (
                &s.command_author_bullet_list,
                MarkdownAuthoringOp::BulletList,
            ),
            (
                &s.command_author_numbered_list,
                MarkdownAuthoringOp::NumberedList,
            ),
            (
                &s.command_author_blockquote,
                MarkdownAuthoringOp::Blockquote,
            ),
        ] {
            Self::author_button(ui, action, label, op, true);
        }
    }

    fn render_insert(ui: &mut egui::Ui, action: &mut AppAction) {
        let s = &crate::i18n::I18nOps::get().search;
        Self::author_button(
            ui,
            action,
            &s.command_author_insert_link,
            MarkdownAuthoringOp::InsertLink,
            true,
        );
        Self::author_button(
            ui,
            action,
            &s.command_author_insert_table,
            MarkdownAuthoringOp::InsertTable,
            true,
        );
    }

    fn author_button(
        ui: &mut egui::Ui,
        action: &mut AppAction,
        label: &str,
        op: MarkdownAuthoringOp,
        enabled: bool,
    ) {
        if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
            Self::close_after_action(ui, action, AppAction::AuthorMarkdown(op));
        }
    }

    pub(super) fn should_offer_markdown_format(path: &std::path::Path, editable: bool) -> bool {
        editable
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    extension.eq_ignore_ascii_case("md")
                        || extension.eq_ignore_ascii_case("markdown")
                })
    }
}
