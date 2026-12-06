use crate::Violation;
use crate::utils::LinterFileOps;
use std::fs;
use std::path::Path;

fn check_line_for_invalid_colors(
    path: &Path,
    line_num: usize,
    line_content: &str,
) -> Option<Violation> {
    let attributes = ["fill=\"", "stroke=\""];

    for attr in attributes {
        let mut search_pos = 0;
        while let Some(start) = line_content[search_pos..].find(attr) {
            let start_idx = search_pos + start + attr.len();
            let Some(end) = line_content[start_idx..].find('"') else {
                break;
            };
            let color_val = &line_content[start_idx..start_idx + end].to_lowercase();

            if !is_allowed_svg_color(color_val) {
                return Some(Violation {
                    file: path.to_path_buf(),
                    line: line_num,
                    column: start_idx,
                    message: format!(
                        "Invalid SVG color detected: `{}` in attribute `{}`. All icons must use `#FFFFFF` (or `none`) to support dynamic tinting.",
                        color_val, attr
                    ),
                });
            }
            search_pos = start_idx + end;
        }
    }

    None
}

fn is_allowed_svg_color(color: &str) -> bool {
    matches!(
        color,
        "none" | "white" | "#ffffff" | "#fff" | "currentcolor"
    )
}

fn get_render_policy(_pack_dir: &str) -> &'static str {
    /* WHY: To support new packs that are NativeColor, return "NativeColor" here. */
    /* WHY: Future extension for e.g. "colorful-emojis" => "NativeColor" */
    "TintedMonochrome"
}

/* WHY: Centralises skip logic for tint validation:
 * - NativeColor packs are exempt by design. */
fn should_skip_tint_check(path: &std::path::Path) -> bool {
    let components: Vec<_> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect();
    let mut after_icons = components.iter().skip_while(|c| *c != "icons");
    let pack_dir = after_icons
        .next()
        .and_then(|_| after_icons.next())
        .map(|s| s.as_ref())
        .unwrap_or("");
    get_render_policy(pack_dir) == "NativeColor"
}

pub struct SvgOps;

impl SvgOps {
    pub fn lint_svg_colors(workspace_root: &Path) -> Vec<Violation> {
        let mut violations = Vec::new();
        let icons_dir = workspace_root.join("assets/icons");
        if !icons_dir.exists() {
            return violations;
        }
        for path in LinterFileOps::collect_files_by_extension(&icons_dir, "svg") {
            if should_skip_tint_check(&path) {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            /* WHY: For TintedMonochrome packs, all icons must use `#FFFFFF` or `currentColor`
             * to support egui's dynamic tinting without destroying icon shapes. */
            if !content.contains("fill=\"") && !content.contains("stroke=\"") {
                violations.push(Violation {
                    file: path.clone(),
                    line: 1,
                    column: 0,
                    message: "Blackout Bug Detected: SVG has neither `fill` nor `stroke`. It will render as black and fail dynamic tinting. Add `fill=\"#FFFFFF\"` or `stroke=\"#FFFFFF\"`.".to_string(),
                });
            }
            for (i, line) in content.lines().enumerate() {
                if let Some(v) = check_line_for_invalid_colors(&path, i + 1, line) {
                    violations.push(v);
                }
            }
        }
        violations
    }

    pub fn lint_duplicate_svgs(workspace_root: &Path) -> Vec<Violation> {
        use super::icons_sync::IconsSyncOps;
        let icons_dir = workspace_root.join("assets/icons");
        if !icons_dir.exists() {
            return Vec::new();
        }
        let duplicate_groups = collect_duplicate_svgs(&icons_dir);
        report_duplicate_svgs(duplicate_groups, IconsSyncOps::get_duplicate_whitelist())
    }
}

fn collect_duplicate_svgs(
    icons_dir: &Path,
) -> std::collections::HashMap<(String, String), Vec<std::path::PathBuf>> {
    let mut content_map = std::collections::HashMap::new();
    for path in LinterFileOps::collect_files_by_extension(icons_dir, "svg") {
        let pack_dir = path
            .iter()
            .skip_while(|&component| component != "icons")
            .nth(1)
            .and_then(|component| component.to_str())
            .unwrap_or("katana")
            .to_string();
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        /* WHY: Ignore the <svg> wrapper so attributes such as dimensions do not create false differences. */
        let inner_content =
            extract_inner_svg(&content).unwrap_or_else(|| content.trim().to_string());
        content_map
            .entry((pack_dir, inner_content))
            .or_insert_with(Vec::new)
            .push(path);
    }
    content_map
}

fn report_duplicate_svgs(
    duplicate_groups: std::collections::HashMap<(String, String), Vec<std::path::PathBuf>>,
    whitelist: &[&str],
) -> Vec<Violation> {
    let mut violations = Vec::new();
    for ((pack_dir, _), paths) in duplicate_groups {
        if paths.len() <= 1 || all_paths_are_whitelisted(&paths, whitelist) {
            continue;
        }
        let names = paths
            .iter()
            .map(|path| path.file_name().unwrap_or_default().to_string_lossy())
            .collect::<Vec<_>>()
            .join(", ");
        violations.extend(paths.into_iter().map(|path| Violation {
            file: path,
            line: 1,
            column: 0,
            message: format!(
                "Duplicate SVG found in theme `{pack_dir}`: identical visual content to {names}. Ensure this icon has a distinct purpose or remove the duplicate."
            ),
        }));
    }
    violations
}

fn all_paths_are_whitelisted(paths: &[std::path::PathBuf], whitelist: &[&str]) -> bool {
    /* WHY: Intentional duplicates are allowed only when every path is whitelisted. */
    paths.iter().all(|path| {
        let path = path.to_string_lossy();
        whitelist.iter().any(|&entry| path.contains(entry))
    })
}

fn extract_inner_svg(c: &str) -> Option<String> {
    let s = c.find("<svg")?;
    let e = c.rfind("</svg>")?;
    let b = c[s..].find('>')? + s;
    if b >= e {
        return None;
    }
    Some(c[b + 1..e].trim().to_string())
}
