use crate::state::command_palette::{
    CommandPaletteExecutePayload, CommandPaletteProvider, CommandPaletteResult,
    CommandPaletteResultKind,
};
use katana_core::workspace::Workspace;

pub const MAX_FILE_RESULTS: usize = 50;
pub const BASE_CONTENT_SCORE: f32 = 0.6;
pub const FILE_PRIMARY_MATCH_SCORE: f32 = 0.9;
pub const FILE_SECONDARY_MATCH_SCORE: f32 = 0.5;

use crate::state::command_inventory::CommandInventory;
use crate::state::document::ViewMode;
use crate::views::panels::preview::DocumentOperationSettings;

/// Provides common application actions from the shared CommandInventory.
pub struct AppCommandProvider {
    pub(crate) operation_settings: DocumentOperationSettings,
    pub(crate) current_mode: ViewMode,
}

impl CommandPaletteProvider for AppCommandProvider {
    fn name(&self) -> &'static str {
        "Commands"
    }

    fn search(
        &self,
        query: &str,
        _workspace: Option<&Workspace>,
        os_bindings: Option<&std::collections::HashMap<String, String>>,
    ) -> Vec<CommandPaletteResult> {
        let commands = CommandInventory::all();
        let msgs = &crate::i18n::I18nOps::get().search;

        let mut results = Vec::new();
        let query_lower = query.to_lowercase();
        let cmd_type = &msgs.command_type_action;

        for cmd in commands {
            if self
                .operation_settings
                .allows_action(&cmd.action, self.current_mode)
                == Some(false)
            {
                continue;
            }

            if let Some(item) = Self::command_result(cmd, &query_lower, cmd_type, os_bindings) {
                results.push(item);
            }
        }
        results
    }
}
impl AppCommandProvider {
    fn command_result(
        cmd: crate::state::command_inventory::CommandInventoryItem,
        query_lower: &str,
        cmd_type: &str,
        os_bindings: Option<&std::collections::HashMap<String, String>>,
    ) -> Option<CommandPaletteResult> {
        let label = (cmd.label)();
        let shortcut = os_bindings
            .and_then(|b| b.get(cmd.id).cloned())
            .or_else(|| cmd.default_shortcuts.first().map(|s| s.to_string()));

        let is_empty = query_lower.is_empty();
        let label_lower = label.to_lowercase();

        if !is_empty && !label_lower.contains(query_lower) {
            return None;
        }
        let (score, kind) = Self::rank(&label_lower, query_lower);
        Some(CommandPaletteResult {
            id: cmd.id.to_string(),
            label,
            secondary_label: Some(format!("{} - {}", cmd.group.localized_name(), cmd_type)),
            shortcut,
            score,
            kind,
            execute_payload: CommandPaletteExecutePayload::DispatchAppAction(cmd.action),
        })
    }

    fn rank(label_lower: &str, query_lower: &str) -> (f32, CommandPaletteResultKind) {
        const COMMAND_BASE_SCORE: f32 = 0.8;
        const EMPTY_QUERY_PENALTY: f32 = 0.2;
        let base_score = COMMAND_BASE_SCORE;
        let is_empty = query_lower.is_empty();
        let score = if is_empty {
            base_score - EMPTY_QUERY_PENALTY
        } else {
            base_score + label_lower.starts_with(query_lower) as u32 as f32
        };
        let kind = if is_empty {
            CommandPaletteResultKind::RecentOrCommon
        } else {
            CommandPaletteResultKind::Action
        };
        (score, kind)
    }
}
/// Provides file results from the workspace.
pub struct WorkspaceFileProvider;

impl CommandPaletteProvider for WorkspaceFileProvider {
    fn name(&self) -> &'static str {
        "Files"
    }

    fn search(
        &self,
        query: &str,
        workspace: Option<&Workspace>,
        _os_bindings: Option<&std::collections::HashMap<String, String>>,
    ) -> Vec<CommandPaletteResult> {
        let mut results = Vec::new();
        if query.is_empty() {
            return results;
        }

        let query_lower = query.to_lowercase();

        if let Some(ws) = workspace {
            let mut file_matches: Vec<std::path::PathBuf> = Vec::new();
            crate::shell_logic::ShellLogicOps::collect_matches(
                &ws.tree,
                &query_lower,
                &[],
                &[],
                &ws.root,
                false, // match_case
                false, // match_word
                false, // use_regex
                &mut file_matches,
            );

            for file_path in file_matches.into_iter().take(MAX_FILE_RESULTS) {
                results.push(Self::file_result(ws, file_path, &query_lower));
            }
        }

        results
    }
}

impl WorkspaceFileProvider {
    fn file_result(
        ws: &Workspace,
        file_path: std::path::PathBuf,
        query_lower: &str,
    ) -> CommandPaletteResult {
        let rel_path =
            crate::shell_logic::ShellLogicOps::relative_full_path(&file_path, Some(&ws.root));

        /* WHY: Keep the file name as the primary label */
        let file_name = file_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| rel_path.clone());

        let score = if file_name.to_lowercase().contains(query_lower) {
            FILE_PRIMARY_MATCH_SCORE
        } else {
            FILE_SECONDARY_MATCH_SCORE
        };

        CommandPaletteResult {
            id: format!("file_{}", rel_path),
            label: file_name,
            secondary_label: Some(rel_path),
            shortcut: None,
            score,
            kind: CommandPaletteResultKind::File,
            execute_payload: CommandPaletteExecutePayload::OpenFile(file_path),
        }
    }
}
pub mod markdown_content;
pub use markdown_content::MarkdownContentProvider;

#[cfg(test)]
mod tests;
