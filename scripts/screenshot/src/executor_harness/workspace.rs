use super::*;

pub(super) fn sleep_frame(fps: f64) {
    std::thread::sleep(Duration::from_secs_f64(1.0 / fps.max(1.0)));
}

pub(super) fn parse_settings_tab(tab: &str) -> (SettingsTab, SettingsSection) {
    let t = match tab {
        "theme" => SettingsTab::Theme,
        "icons" => SettingsTab::Icons,
        "font" => SettingsTab::Font,
        "layout" => SettingsTab::Layout,
        "workspace" => SettingsTab::Workspace,
        "updates" => SettingsTab::Updates,
        "behavior" => SettingsTab::Behavior,
        "shortcuts" => SettingsTab::Shortcuts,
        "linter" => SettingsTab::Linter,
        other => {
            println!("  WARNING: unknown settings tab {other:?}, defaulting to theme");
            SettingsTab::Theme
        }
    };
    let s = t.section();
    (t, s)
}

pub(super) fn first_file_in_tree(tree: &[TreeEntry]) -> Option<PathBuf> {
    for entry in tree {
        match entry {
            TreeEntry::File { path } => return Some(path.clone()),
            TreeEntry::Directory { children, .. } => {
                if let Some(p) = first_file_in_tree(children) {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub(super) fn find_workspace_file(
    tree: &[TreeEntry],
    workspace_root: Option<&Path>,
    requested: &str,
) -> Option<PathBuf> {
    if let Some(root) = workspace_root {
        if let Some(path) = find_file_by_relative_path(tree, root, Path::new(requested)) {
            return Some(path);
        }
    }
    find_file_by_name(tree, requested)
}

fn find_file_by_relative_path(
    tree: &[TreeEntry],
    workspace_root: &Path,
    requested: &Path,
) -> Option<PathBuf> {
    let requested = normalize_relative_path(requested);
    for entry in tree {
        match entry {
            TreeEntry::File { path } => {
                let Ok(relative) = path.strip_prefix(workspace_root) else {
                    continue;
                };
                if normalize_relative_path(relative) == requested {
                    return Some(path.clone());
                }
            }
            TreeEntry::Directory { children, .. } => {
                if let Some(path) = find_file_by_relative_path(children, workspace_root, &requested)
                {
                    return Some(path);
                }
            }
        }
    }
    None
}

fn find_file_by_name(tree: &[TreeEntry], name: &str) -> Option<PathBuf> {
    for entry in tree {
        match entry {
            TreeEntry::File { path } => {
                if path.file_name().and_then(|n| n.to_str()) == Some(name) {
                    return Some(path.clone());
                }
            }
            TreeEntry::Directory { children, .. } => {
                if let Some(p) = find_file_by_name(children, name) {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub(super) fn normalize_relative_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            Component::Normal(part) => normalized.push(part),
            Component::RootDir | Component::Prefix(_) => {
                normalized.push(component.as_os_str());
            }
        }
    }
    normalized
}
