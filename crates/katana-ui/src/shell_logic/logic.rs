use super::*;
use std::path::Path;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV1A_PRIME: u64 = 0x100000001b3;

impl ShellLogicOps {
    pub fn hash_str(s: &str) -> u64 {
        let mut h: u64 = FNV1A_OFFSET_BASIS;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(FNV1A_PRIME);
        }
        h
    }

    pub fn relative_full_path(path: &Path, ws_root: Option<&Path>) -> String {
        let rel = match ws_root {
            Some(root) => path.strip_prefix(root).unwrap_or(path),
            None => path,
        };
        rel.display().to_string()
    }

    pub fn export_html_to_tmp(
        path: &std::path::Path,
        source: &str,
        preset: &katana_core::markdown::color_preset::DiagramColorPreset,
    ) -> Result<std::path::PathBuf, String> {
        Self::export_html_to_tmp_with_theme(
            path,
            source,
            katana_core::markdown::ExportConfig::theme_from_preset(preset),
        )
    }

    pub fn export_html_to_tmp_with_theme(
        path: &std::path::Path,
        source: &str,
        theme: katana_core::markdown::DiagramThemeSnapshot,
    ) -> Result<std::path::PathBuf, String> {
        let exporter = katana_core::markdown::HtmlExporter;

        let hash = Self::hash_str(&path.to_string_lossy());
        let filename = format!("katana_export_{hash}.html");
        let output_path = std::env::temp_dir().join(filename);
        let input = katana_core::markdown::ExportInput {
            format: katana_core::markdown::ExportFormat::Html,
            markdown_source: source.to_string(),
            source_path: path.to_path_buf(),
            output_path: output_path.clone(),
            config: katana_core::markdown::ExportConfig::with_theme(theme),
        };
        katana_core::markdown::ExporterTrait::export(&exporter, &input)
            .map_err(|e| e.to_string())?;
        Ok(output_path)
    }

    pub fn export_named_html_to_tmp(
        source: &str,
        filename: &str,
        preset: &katana_core::markdown::color_preset::DiagramColorPreset,
        base_dir: Option<&std::path::Path>,
    ) -> Result<std::path::PathBuf, String> {
        Self::export_named_html_to_tmp_with_theme(
            source,
            filename,
            katana_core::markdown::ExportConfig::theme_from_preset(preset),
            base_dir,
        )
    }

    pub fn export_named_html_to_tmp_with_theme(
        source: &str,
        filename: &str,
        theme: katana_core::markdown::DiagramThemeSnapshot,
        base_dir: Option<&std::path::Path>,
    ) -> Result<std::path::PathBuf, String> {
        let exporter = katana_core::markdown::HtmlExporter;
        let output_path = std::env::temp_dir().join(filename);
        let source_path = base_dir
            .map(|dir| dir.join(filename).with_extension("md"))
            .unwrap_or_else(|| std::path::PathBuf::from(filename).with_extension("md"));
        let input = katana_core::markdown::ExportInput {
            format: katana_core::markdown::ExportFormat::Html,
            markdown_source: source.to_string(),
            source_path,
            output_path: output_path.clone(),
            config: katana_core::markdown::ExportConfig::with_theme(theme),
        };
        katana_core::markdown::ExporterTrait::export(&exporter, &input)
            .map_err(|e| e.to_string())?;
        Ok(output_path)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn collect_matches(
        tree: &[katana_core::workspace::TreeEntry],
        query: &str,
        include: &[regex::Regex],
        exclude: &[regex::Regex],
        root: &Path,
        match_case: bool,
        match_word: bool,
        use_regex: bool,
        results: &mut Vec<std::path::PathBuf>,
    ) {
        let mut pattern = if use_regex {
            query.to_string()
        } else {
            regex::escape(query)
        };
        if match_word {
            pattern = format!(r"\b{}\b", pattern);
        }
        let query_re = if query.is_empty() {
            None
        } else {
            regex::RegexBuilder::new(&pattern)
                .case_insensitive(!match_case)
                .build()
                .ok()
        };
        Self::collect_paths(tree, query_re.as_ref(), include, exclude, root, results);
    }
    fn collect_paths(
        tree: &[katana_core::workspace::TreeEntry],
        query_re: Option<&regex::Regex>,
        include: &[regex::Regex],
        exclude: &[regex::Regex],
        root: &Path,
        results: &mut Vec<std::path::PathBuf>,
    ) {
        for entry in tree {
            match entry {
                katana_core::workspace::TreeEntry::File { path } => {
                    if Self::matches(path, root, query_re, include, exclude) {
                        results.push(path.clone());
                    }
                }
                katana_core::workspace::TreeEntry::Directory { children, .. } => {
                    Self::collect_paths(children, query_re, include, exclude, root, results)
                }
            }
        }
    }
    fn matches(
        path: &Path,
        root: &Path,
        query_re: Option<&regex::Regex>,
        include: &[regex::Regex],
        exclude: &[regex::Regex],
    ) -> bool {
        let rel = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        query_re.is_none_or(|re| re.is_match(&name) || re.is_match(&rel))
            && (include.is_empty() || include.iter().any(|re| re.is_match(&rel)))
            && !exclude.iter().any(|re| re.is_match(&rel))
    }
    pub fn format_tree_tooltip(name: &str, path: &Path) -> String {
        let mut tooltip = format!("{name}\n{}", path.display());
        let Ok(metadata) = path.metadata() else {
            tooltip.push_str("\nMetadata unavailable");
            return tooltip;
        };
        let Ok(modified) = metadata.modified() else {
            return tooltip;
        };
        tooltip.push_str(&format!("\nModified: {:?}", modified));
        tooltip
    }
}
