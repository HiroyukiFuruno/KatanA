use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

const GRANDFATHERED_DUPLICATES: &[&str] = &[
    "Settings",
    "Workspace",
    "Refresh Document",
    "Toggle Slideshow",
    "Use Workspace-Local Configuration",
    "Zoom Out",
    "Zoom In",
    "Check for Updates",
    "Official Website",
    "Behavior",
    "Modified",
    "Open Workspace",
    "Markdown Document",
    "Delete",
    "Open File",
    "Open Folder",
    "Pinned",
    "Name",
    "Refresh",
    "Reset",
    "Create File",
    "Create Folder",
    "Close",
    "Save",
    "Undo",
    "Redo",
    "Copy",
    "Paste",
    "Cut",
];

const MIN_DUPLICATE_VALUE_LEN: usize = 8;

pub struct LocaleAuditOps;

impl LocaleAuditOps {
    /// Rule: i18n-unused-keys
    ///
    /// Scans en.json and checks whether each leaf key is referenced in Rust source files
    /// under `crates/`. Keys with no usage should be removed.
    /// A key `section.key` is considered used if any `.rs` file contains the string
    /// `section.key` or just the leaf name (e.g. `key`).
    pub fn lint_unused_keys(workspace_root: &Path, locale_dir: &Path) -> Vec<crate::Violation> {
        let en_path = locale_dir.join("en.json");
        let Some(leaf_keys) = Self::locale_values(&en_path) else {
            return vec![];
        };
        let source_corpus = Self::rust_source_corpus(workspace_root);

        leaf_keys
            .keys()
            .filter(|key_path| !Self::key_is_referenced(key_path, &source_corpus))
            .map(|key_path| {
                crate::utils::ViolationReporterOps::locale_violation(
                    &en_path,
                    format!(
                        "Locale key `{key_path}` is not referenced in any Rust source file. \
                         Consider removing it to keep translations lean."
                    ),
                )
            })
            .collect()
    }

    /// Rule: i18n-duplicate-values
    ///
    /// Within a single locale file, detects leaf string values that appear under two or more
    /// keys belonging to *different* top-level sections. This pattern suggests the string
    /// should live in `common` rather than being duplicated across sections.
    pub fn lint_duplicate_values_within_file(locale_file: &Path) -> Vec<crate::Violation> {
        let Some(leaf_values) = Self::locale_values(locale_file) else {
            return vec![];
        };

        let common_values = Self::common_values(&leaf_values);
        let value_to_keys = Self::duplicate_value_index(&leaf_values, &common_values);

        value_to_keys
            .iter()
            .filter(|(_, keys)| Self::spans_multiple_sections(keys))
            .map(|(value, keys)| {
                let key_list = keys.join("`, `");
                crate::utils::ViolationReporterOps::locale_violation(
                    locale_file,
                    format!(
                        "Locale value \"{value}\" appears in multiple sections under keys: \
                         `{key_list}`. Consider consolidating into `common` to avoid \
                         maintaining the same translation in multiple places."
                    ),
                )
            })
            .collect()
    }

    fn locale_values(locale_file: &Path) -> Option<BTreeMap<String, String>> {
        use crate::utils::LinterJsonOps;

        let json = LinterJsonOps::parse_json_file(locale_file).ok()?;
        let mut values = BTreeMap::new();
        LinterJsonOps::collect_json_values(&json, None, &mut values);
        Some(values)
    }

    fn rust_source_corpus(workspace_root: &Path) -> String {
        use crate::utils::LinterFileOps;

        /* WHY: Collect all Rust source text once to avoid per-key file reads. */
        let rust_files =
            LinterFileOps::collect_files_by_extension(&workspace_root.join("crates"), "rs");
        rust_files
            .iter()
            .filter_map(|path| std::fs::read_to_string(path).ok())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn key_is_referenced(key_path: &str, source_corpus: &str) -> bool {
        /* WHY: Rust accesses take forms like `msgs.section.key`, so check the full
         * path, the last-two-segment path, and the bare leaf name. */
        let parts: Vec<&str> = key_path.split('.').collect();
        let leaf = *parts.last().unwrap_or(&"");
        let section_leaf = if parts.len() >= 2 {
            format!("{}.{}", parts[parts.len() - 2], leaf)
        } else {
            key_path.to_owned()
        };
        source_corpus.contains(key_path)
            || source_corpus.contains(&section_leaf)
            || source_corpus.contains(leaf)
    }

    fn common_values(values: &BTreeMap<String, String>) -> HashSet<String> {
        /* WHY: Values already defined in `common` are the canonical source —
         * their presence elsewhere is intentional (referencing the shared key). */
        values
            .iter()
            .filter(|(key, _)| key.starts_with("common."))
            .map(|(_, value)| value.clone())
            .collect()
    }

    fn duplicate_value_index(
        values: &BTreeMap<String, String>,
        common_values: &HashSet<String>,
    ) -> HashMap<String, Vec<String>> {
        /* WHY: Build a reverse index: value → list of key paths that carry it. */
        values
            .iter()
            .fold(HashMap::new(), |mut index, (key, value)| {
                let is_trivial = value.len() < MIN_DUPLICATE_VALUE_LEN
                    || value
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
                    || value.starts_with('{')
                    || common_values.contains(value)
                    || GRANDFATHERED_DUPLICATES.contains(&value.as_str());
                if !is_trivial {
                    index.entry(value.clone()).or_default().push(key.clone());
                }
                index
            })
    }

    fn spans_multiple_sections(keys: &[String]) -> bool {
        if keys.len() < 2 {
            return false;
        }
        /* WHY: Only report duplicates that span different top-level sections —
         * a cross-section duplicate is a consolidation candidate for `common`. */
        keys.iter()
            .map(|key| key.split('.').next().unwrap_or(""))
            .collect::<HashSet<_>>()
            .len()
            >= 2
    }
}
