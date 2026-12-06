use crate::Violation;
use crate::utils::LinterFileOps;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

pub struct IconsSyncOps;

impl IconsSyncOps {
    pub fn lint(workspace_root: &Path) -> Vec<Violation> {
        let types_rs_path = workspace_root.join("crates/katana-ui/src/icon/types.rs");
        let icons_dir = workspace_root.join("assets/icons");
        if !types_rs_path.exists() || !icons_dir.exists() {
            return Vec::new();
        }
        let Ok(content) = fs::read_to_string(&types_rs_path) else {
            return Vec::new();
        };
        let mut registered_icons = HashSet::new();
        for line in content.lines() {
            Self::extract_registered_icon(line, &mut registered_icons);
        }
        let Some(theme_packs) = Self::theme_packs(&icons_dir) else {
            return Vec::new();
        };
        let mut violations = Vec::new();
        let (per_theme_icons, file_contents) =
            Self::scan_themes(&icons_dir, &theme_packs, &registered_icons, &mut violations);
        Self::report_missing_icons(
            &types_rs_path,
            &content,
            &theme_packs,
            &per_theme_icons,
            &mut violations,
        );
        Self::report_duplicate_svgs(file_contents, &mut violations);
        violations
    }
    fn theme_packs(icons_dir: &Path) -> Option<Vec<String>> {
        let entries = fs::read_dir(icons_dir).ok()?;
        let mut theme_packs = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().unwrap().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name != "system" {
                    theme_packs.push(name);
                }
            }
        }
        Some(theme_packs)
    }
    fn scan_themes(
        icons_dir: &Path,
        theme_packs: &[String],
        registered_icons: &HashSet<String>,
        violations: &mut Vec<Violation>,
    ) -> (
        HashMap<String, HashSet<String>>,
        HashMap<String, Vec<String>>,
    ) {
        let mut per_theme_icons = HashMap::new();
        let mut file_contents = HashMap::new();
        for theme in theme_packs {
            let theme_dir = icons_dir.join(theme);
            let actual_icons =
                Self::scan_theme(&theme_dir, registered_icons, &mut file_contents, violations);
            per_theme_icons.insert(theme.clone(), actual_icons);
        }
        (per_theme_icons, file_contents)
    }
    fn scan_theme(
        theme_dir: &Path,
        registered_icons: &HashSet<String>,
        file_contents: &mut HashMap<String, Vec<String>>,
        violations: &mut Vec<Violation>,
    ) -> HashSet<String> {
        let mut actual_icons = HashSet::new();
        for svg_path in LinterFileOps::collect_files_by_extension(theme_dir, "svg") {
            if let Some(icon) = super::icons_sync_scan::scan_svg(
                theme_dir,
                &svg_path,
                registered_icons,
                file_contents,
                violations,
            ) {
                actual_icons.insert(icon);
            }
        }
        actual_icons
    }
    fn report_missing_icons(
        types_rs_path: &Path,
        content: &str,
        theme_packs: &[String],
        per_theme_icons: &HashMap<String, HashSet<String>>,
        violations: &mut Vec<Violation>,
    ) {
        for (i, line) in content.lines().enumerate() {
            let Some((icon_path, column)) = Self::registered_path(line) else {
                continue;
            };
            Self::report_missing_for_themes(
                types_rs_path,
                i + 1,
                column,
                icon_path,
                theme_packs,
                per_theme_icons,
                violations,
            );
        }
    }
    fn registered_path(line: &str) -> Option<(&str, usize)> {
        let pos = line.find("=>")?;
        let start = line[pos..].find('"')?;
        let end = line[pos + start + 1..].find('"')?;
        Some((&line[pos + start + 1..pos + start + 1 + end], pos + start))
    }
    fn report_missing_for_themes(
        types_rs_path: &Path,
        line: usize,
        column: usize,
        icon_path: &str,
        theme_packs: &[String],
        per_theme_icons: &HashMap<String, HashSet<String>>,
        violations: &mut Vec<Violation>,
    ) {
        for theme in theme_packs {
            let Some(actual_icons) = per_theme_icons.get(theme) else {
                continue;
            };
            if icon_path.starts_with("../system/") || actual_icons.contains(icon_path) {
                continue;
            }
            violations.push(Violation {
                file: types_rs_path.to_path_buf(),
                line,
                column,
                message: format!(
                    "Icon `{}` is registered in marco, but missing from theme pack `{}`.",
                    icon_path, theme
                ),
            });
        }
    }
    fn report_duplicate_svgs(
        file_contents: HashMap<String, Vec<String>>,
        violations: &mut Vec<Violation>,
    ) {
        let whitelist = super::icons_sync_whitelist::duplicate_whitelist();
        for (_hash, paths) in file_contents {
            if paths.len() <= 1 {
                continue;
            }
            let all_whitelisted = paths.iter().all(|p| {
                let normalized_p = p.replace('\\', "/");
                whitelist.iter().any(|&w| normalized_p.contains(w))
            });
            if all_whitelisted {
                continue;
            }
            let message = format!(
                "Duplicate SVGs detected (identical contents). If intentional, add to the whitelist. Otherwise, unique icons are required. See `.gemini/antigravity/skills/svg-icon-management/SKILL.md` for policy. Duplicates: {:?}",
                paths
            );
            violations.push(Violation {
                file: Path::new(&paths[0]).to_path_buf(),
                line: 1,
                column: 0,
                message,
            });
        }
    }
    fn extract_registered_icon(line: &str, registered_icons: &mut HashSet<String>) {
        if let Some(pos) = line.find("=>")
            && let Some(start) = line[pos..].find('"')
            && let Some(end) = line[pos + start + 1..].find('"')
        {
            registered_icons.insert(line[pos + start + 1..pos + start + 1 + end].to_string());
        }
    }

    pub fn get_duplicate_whitelist() -> &'static [&'static str] {
        super::icons_sync_whitelist::duplicate_whitelist()
    }
}
