use crate::Violation;
use std::collections::HashMap;
use std::path::Path;

pub struct ShortcutOps;

impl ShortcutOps {
    pub fn lint(root: &Path) -> Vec<Violation> {
        let os_command_path = root.join("crates/katana-ui/resources/os_commands.json");
        let Some((content, obj)) = Self::load_commands(&os_command_path) else {
            return Vec::new();
        };
        let mut violations = Vec::new();
        let mut seen_shortcuts = HashMap::new();
        Self::scan_commands(
            obj,
            &content,
            &os_command_path,
            &mut seen_shortcuts,
            &mut violations,
        );
        violations.sort_by_key(|v| v.line);
        violations
    }

    fn load_commands(path: &Path) -> Option<(String, serde_json::Map<String, serde_json::Value>)> {
        let content = std::fs::read_to_string(path).ok()?;
        let parsed = serde_json::from_str::<serde_json::Value>(&content).ok()?;
        Some((content, parsed.as_object()?.clone()))
    }

    fn scan_commands(
        obj: serde_json::Map<String, serde_json::Value>,
        content: &str,
        path: &Path,
        seen: &mut HashMap<String, HashMap<String, String>>,
        violations: &mut Vec<Violation>,
    ) {
        for (key, value) in obj {
            if key.starts_with("modifier_") {
                continue;
            }
            if let Some(os_obj) = value.as_object() {
                Self::process_os_shortcuts(key.as_str(), os_obj, content, path, seen, violations);
            }
        }
    }

    fn process_os_shortcuts(
        key: &str,
        os_obj: &serde_json::Map<String, serde_json::Value>,
        content: &str,
        os_command_path: &Path,
        seen_shortcuts: &mut HashMap<String, HashMap<String, String>>,
        violations: &mut Vec<Violation>,
    ) {
        for (os, shortcut_val) in os_obj {
            Self::process_shortcut(
                key,
                os,
                shortcut_val,
                content,
                os_command_path,
                seen_shortcuts,
                violations,
            );
        }
    }

    fn process_shortcut(
        key: &str,
        os: &str,
        shortcut_val: &serde_json::Value,
        content: &str,
        os_command_path: &Path,
        seen_shortcuts: &mut HashMap<String, HashMap<String, String>>,
        violations: &mut Vec<Violation>,
    ) {
        let Some(shortcut) = shortcut_val.as_str() else {
            return;
        };

        if shortcut.trim().is_empty() {
            return;
        }

        Self::record_shortcut(
            key,
            os,
            shortcut,
            content,
            os_command_path,
            seen_shortcuts,
            violations,
        );
    }

    fn record_shortcut(
        key: &str,
        os: &str,
        shortcut: &str,
        content: &str,
        os_command_path: &Path,
        seen_shortcuts: &mut HashMap<String, HashMap<String, String>>,
        violations: &mut Vec<Violation>,
    ) {
        let os_map = seen_shortcuts.entry(os.to_string()).or_default();
        let Some(existing_key) = os_map.get(shortcut) else {
            os_map.insert(shortcut.to_string(), key.to_string());
            return;
        };
        let line_num = content
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(shortcut) && line.contains(&format!("\"{os}\"")))
            .map(|(idx, _)| idx + 1)
            .unwrap_or(1);
        violations.push(Violation {
            file: os_command_path.to_path_buf(),
            line: line_num,
            column: 0,
            message: format!(
                "Duplicate shortcut '{}' found for OS '{}'. Used by both '{}' and '{}'.",
                shortcut, os, existing_key, key
            ),
        });
    }
}
