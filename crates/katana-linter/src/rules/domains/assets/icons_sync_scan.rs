use crate::Violation;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

const EXTENSION_LEN: usize = 4;

pub(super) fn scan_svg(
    theme_dir: &Path,
    svg_path: &Path,
    registered_icons: &HashSet<String>,
    file_contents: &mut HashMap<String, Vec<String>>,
    violations: &mut Vec<Violation>,
) -> Option<String> {
    let rel_path = svg_path.strip_prefix(theme_dir).ok()?;
    let mut path_str = rel_path.to_string_lossy().to_string();
    if path_str.ends_with(".svg") {
        path_str.truncate(path_str.len() - EXTENSION_LEN);
    }
    let normalized_path = path_str.replace('\\', "/");
    if !registered_icons.contains(&normalized_path) {
        violations.push(Violation {
            file: svg_path.to_path_buf(),
            line: 1,
            column: 0,
            message: format!(
                "SVG file found but not registered in types.rs `define_icons!` macro: {}",
                normalized_path
            ),
        });
    }
    record_svg_hash(svg_path, file_contents);
    Some(normalized_path)
}

fn record_svg_hash(path: &Path, file_contents: &mut HashMap<String, Vec<String>>) {
    let Ok(content) = fs::read(path) else {
        return;
    };
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    file_contents
        .entry(format!("{:x}", hasher.finish()))
        .or_default()
        .push(path.to_string_lossy().to_string());
}
