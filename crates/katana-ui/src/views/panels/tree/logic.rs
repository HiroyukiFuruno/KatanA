use super::types::*;

impl TreeLogicOps {
    pub fn gather_visible_paths(
        entries: &[katana_core::workspace::TreeEntry],
        regex: &regex::Regex,
        is_negated: bool,
        ws_root: &std::path::Path,
        visible: &mut std::collections::HashSet<std::path::PathBuf>,
    ) -> bool {
        let mut any_visible = false;
        for entry in entries {
            match entry {
                katana_core::workspace::TreeEntry::File { path } => {
                    any_visible |= Self::show_file(path, regex, is_negated, ws_root, visible);
                }
                katana_core::workspace::TreeEntry::Directory { path, children } => {
                    any_visible |=
                        Self::show_directory(path, children, regex, is_negated, ws_root, visible);
                }
            }
        }
        any_visible
    }

    fn show_file(
        path: &std::path::Path,
        regex: &regex::Regex,
        is_negated: bool,
        ws_root: &std::path::Path,
        visible: &mut std::collections::HashSet<std::path::PathBuf>,
    ) -> bool {
        let rel = crate::shell_logic::ShellLogicOps::relative_full_path(path, Some(ws_root));
        let is_match = regex.is_match(&rel);
        let should_show = if is_negated { !is_match } else { is_match };
        if should_show {
            visible.insert(path.to_path_buf());
        }
        should_show
    }

    fn show_directory(
        path: &std::path::Path,
        children: &[katana_core::workspace::TreeEntry],
        regex: &regex::Regex,
        is_negated: bool,
        ws_root: &std::path::Path,
        visible: &mut std::collections::HashSet<std::path::PathBuf>,
    ) -> bool {
        let dir_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if dir_name.starts_with('.') {
            return false;
        }
        let rel = crate::shell_logic::ShellLogicOps::relative_full_path(path, Some(ws_root));
        let is_match = regex.is_match(&rel);
        let should_show_self = if is_negated { !is_match } else { is_match };
        let child_visible =
            Self::gather_visible_paths(children, regex, is_negated, ws_root, visible);
        if child_visible || should_show_self {
            visible.insert(path.to_path_buf());
            return true;
        }
        false
    }

    pub fn find_node_in_tree<'a>(
        entries: &'a [katana_core::workspace::TreeEntry],
        target: &std::path::Path,
    ) -> Option<&'a katana_core::workspace::TreeEntry> {
        for entry in entries {
            match entry {
                katana_core::workspace::TreeEntry::Directory { path, children } => {
                    if path == target {
                        return Some(entry);
                    }
                    if target.starts_with(path)
                        && let Some(found) = Self::find_node_in_tree(children, target)
                    {
                        return Some(found);
                    }
                }
                katana_core::workspace::TreeEntry::File { path } => {
                    if path == target {
                        return Some(entry);
                    }
                }
            }
        }
        None
    }
}
