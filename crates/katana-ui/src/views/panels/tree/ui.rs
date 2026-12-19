use super::types::*;
use crate::shell_ui::TreeRenderContext;
use eframe::egui;
use katana_core::workspace::TreeEntry;

mod menu;

impl<'a, 'b, 'c> TreeContextMenu<'a, 'b, 'c> {
    pub fn new(
        path: &'a std::path::Path,
        is_dir: bool,
        children: Option<&'a [katana_core::workspace::TreeEntry]>,
        entry: Option<&'a katana_core::workspace::TreeEntry>,
        ctx: &'a mut TreeRenderContext<'b, 'c>,
    ) -> Self {
        Self {
            path,
            is_dir,
            children,
            entry,
            ctx,
        }
    }

    pub fn show(self, ui: &mut egui::Ui) {
        let path = self.path;
        let is_dir = self.is_dir;
        let children = self.children;
        let entry = self.entry;
        let ctx = self.ctx;
        let target_dir = if is_dir {
            path.to_path_buf()
        } else {
            path.parent().unwrap_or(path).to_path_buf()
        };

        if is_dir {
            if !Self::show_directory_menu(ui, path, children, ctx, target_dir) {
                return;
            }
        } else if entry.is_some() {
            Self::show_file_menu(ui, path, entry, ctx);
        }

        Self::show_common_menu(ui, path, ctx);
    }

    fn show_directory_menu(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        children: Option<&[TreeEntry]>,
        ctx: &mut TreeRenderContext<'_, '_>,
        target_dir: std::path::PathBuf,
    ) -> bool {
        Self::show_directory_setup(ui, path, ctx, target_dir);
        ui.separator();
        let Some(children) = children else {
            return false;
        };
        Self::show_recursive_menu(ui, path, children, ctx);
        true
    }

    fn show_directory_setup(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        ctx: &mut TreeRenderContext<'_, '_>,
        target_dir: std::path::PathBuf,
    ) {
        let msg = &crate::i18n::I18nOps::get().action;
        if ui.button(msg.new_file.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::RequestNewFile(target_dir.clone());
            ui.close();
        }
        if ui.button(msg.new_directory.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::RequestNewDirectory(target_dir);
            ui.close();
        }
        if ui.button(msg.format_directory_markdown.clone()).clicked() {
            *ctx.action = Self::format_directory_markdown_action(path);
            ui.close();
        }
        ui.separator();
        if ui
            .button(crate::i18n::I18nOps::get().menu.open_workspace.clone())
            .clicked()
        {
            *ctx.action = crate::app_state::AppAction::OpenWorkspace(path.to_path_buf());
            ui.close();
        }
    }

    fn show_recursive_menu(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        children: &[TreeEntry],
        ctx: &mut TreeRenderContext<'_, '_>,
    ) {
        let msg = &crate::i18n::I18nOps::get().action;
        if ui.button(msg.recursive_expand.clone()).clicked() {
            let paths = Self::collect_directory_paths(children);
            ctx.expanded_directories.insert(path.to_path_buf());
            ctx.expanded_directories.extend(paths);
            ui.close();
        }
        if ui.button(msg.recursive_open_all.clone()).clicked() {
            let paths = Self::collect_markdown_paths(children);
            if !paths.is_empty() {
                *ctx.action = crate::app_state::AppAction::OpenMultipleDocuments(paths);
            }
            ui.close();
        }
        crate::widgets::MenuButtonOps::show(
            ui,
            &crate::i18n::I18nOps::get().tab.add_to_group,
            |ui| {
                super::tab_group_menu::TabGroupMenu::render(ui, path, ctx, true, Some(children));
            },
        );
    }

    fn collect_directory_paths(children: &[TreeEntry]) -> Vec<std::path::PathBuf> {
        children
            .iter()
            .flat_map(|child| {
                let mut paths = Vec::new();
                child.collect_all_directory_paths(&mut paths);
                paths
            })
            .collect()
    }

    fn collect_markdown_paths(children: &[TreeEntry]) -> Vec<std::path::PathBuf> {
        children
            .iter()
            .flat_map(|child| {
                let mut paths = Vec::new();
                child.collect_all_markdown_file_paths(&mut paths);
                paths
            })
            .collect()
    }

    fn show_file_menu(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        entry: Option<&TreeEntry>,
        ctx: &mut TreeRenderContext<'_, '_>,
    ) {
        let msg = &crate::i18n::I18nOps::get().action;
        if ui.button(msg.open.clone()).clicked() {
            *ctx.action = crate::app_state::AppAction::SelectDocument(path.to_path_buf());
            ui.close();
        }
        if Self::should_offer_markdown_format(entry)
            && ui.button(msg.format_markdown_file.clone()).clicked()
        {
            *ctx.action = crate::app_state::AppAction::FormatMarkdownFile(path.to_path_buf());
            ui.close();
        }
        crate::widgets::MenuButtonOps::show(
            ui,
            &crate::i18n::I18nOps::get().tab.add_to_group,
            |ui| {
                super::tab_group_menu::TabGroupMenu::render(ui, path, ctx, false, None);
            },
        );
    }

    pub(super) fn should_offer_markdown_format(entry: Option<&TreeEntry>) -> bool {
        entry.is_some_and(TreeEntry::is_markdown)
    }

    pub(super) fn format_directory_markdown_action(
        path: &std::path::Path,
    ) -> crate::app_state::AppAction {
        crate::app_state::AppAction::FormatWorkspaceMarkdown(path.to_path_buf())
    }
}
