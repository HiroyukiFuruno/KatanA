use crate::Violation;
use crate::utils::LinterParserOps;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

#[cfg(test)]
mod tests;

struct AppActionVisitor {
    actions: HashSet<String>,
}

impl<'ast> Visit<'ast> for AppActionVisitor {
    fn visit_path(&mut self, node: &'ast syn::Path) {
        if node.segments.len() >= 2 {
            let last_two: Vec<_> = node.segments.iter().rev().take(2).collect();
            if last_two[1].ident == "AppAction" {
                self.actions.insert(last_two[0].ident.to_string());
            }
        }
        visit::visit_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        let tokens_str = node.tokens.to_string();
        /* WHY: Tokens are separated by spaces, e.g. "AppAction :: Quit" */
        let parts: Vec<&str> = tokens_str.split_whitespace().collect();
        for i in 0..parts.len() {
            if parts[i] == "AppAction" && i + 2 < parts.len() && parts[i + 1] == "::" {
                /* WHY: If it's a valid identifier, insert it */
                let ident = parts[i + 2];
                if ident.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    self.actions.insert(ident.to_string());
                }
            }
        }
        visit::visit_macro(self, node);
    }
}

pub struct GlobalMenuParityOps;

impl GlobalMenuParityOps {
    pub fn lint(workspace_root: &Path) -> Vec<Violation> {
        let global_menu_paths = Self::global_menu_paths(workspace_root);
        let native_menu_path = workspace_root.join("crates/katana-ui/src/native_menu/mod.rs");

        if global_menu_paths.is_empty() {
            return vec![];
        }
        let Some(native_actions) = Self::collect_actions(std::slice::from_ref(&native_menu_path))
        else {
            return vec![];
        };
        let Some(global_actions) = Self::collect_actions(&global_menu_paths) else {
            return vec![];
        };

        Self::build_violations(
            &global_menu_paths,
            native_menu_path,
            global_actions,
            native_actions,
        )
    }

    fn collect_actions(paths: &[PathBuf]) -> Option<HashSet<String>> {
        let mut visitor = AppActionVisitor {
            actions: HashSet::new(),
        };
        for path in paths {
            let ast = LinterParserOps::parse_file(path).ok()?;
            visitor.visit_file(&ast);
        }
        Some(visitor.actions)
    }

    fn build_violations(
        global_menu_paths: &[PathBuf],
        native_menu_path: PathBuf,
        mut global_actions: HashSet<String>,
        mut native_actions: HashSet<String>,
    ) -> Vec<Violation> {
        /* WHY: Remove exceptions that are intentionally asymmetric between platforms */
        global_actions.remove("Quit"); // Quit is handled natively by NSApplication on macOS
        native_actions.remove("None"); // None is returned for unhandled tags

        let (diff1, diff2) = Self::action_differences(&global_actions, &native_actions);

        if diff1.is_empty() && diff2.is_empty() {
            return Vec::new();
        }
        let msg = format!(
            "Menu parity violation! AppAction items mismatch between Windows/Linux (global_menu*.rs) and macOS (native_menu). In global_menu*.rs but not in native_menu/mod.rs: {:?}. In native_menu/mod.rs but not in global_menu*.rs: {:?}",
            diff1, diff2
        );
        vec![
            Violation {
                file: global_menu_paths[0].clone(),
                line: 1,
                column: 1,
                message: msg.clone(),
            },
            Violation {
                file: native_menu_path,
                line: 1,
                column: 1,
                message: msg,
            },
        ]
    }

    fn action_differences(
        global_actions: &HashSet<String>,
        native_actions: &HashSet<String>,
    ) -> (Vec<String>, Vec<String>) {
        let mut global_only: Vec<_> = global_actions.difference(native_actions).cloned().collect();
        let mut native_only: Vec<_> = native_actions.difference(global_actions).cloned().collect();
        global_only.sort();
        native_only.sort();
        (global_only, native_only)
    }

    fn global_menu_paths(workspace_root: &Path) -> Vec<PathBuf> {
        let app_frame_dir = workspace_root.join("crates/katana-ui/src/views/app_frame");
        let Ok(entries) = std::fs::read_dir(app_frame_dir) else {
            return vec![];
        };
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| Self::is_global_menu_module(path))
            .collect();
        paths.sort();
        paths
    }

    fn is_global_menu_module(path: &Path) -> bool {
        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            return false;
        };
        file_name.starts_with("global_menu") && file_name.ends_with(".rs")
    }
}
