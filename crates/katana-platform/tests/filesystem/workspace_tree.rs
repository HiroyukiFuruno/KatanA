use super::*;

#[test]
fn target_directory_is_excluded_from_workspace() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("docs.md"), "# Docs").unwrap();
    fs::create_dir(tmp.path().join("target")).unwrap();
    fs::write(tmp.path().join("target").join("build.md"), "# Build output").unwrap();

    let svc = FilesystemService::new();
    let ignored = katana_platform::settings::DEFAULT_IGNORED_DIRECTORIES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            10,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    let paths: Vec<_> = ws
        .tree
        .iter()
        .map(|e| e.path().to_string_lossy().to_string())
        .collect();
    assert!(!paths.iter().any(|p| p.contains("target")));
}

#[test]
fn node_modules_directory_is_excluded_from_workspace() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("index.md"), "# Index").unwrap();
    fs::create_dir(tmp.path().join("node_modules")).unwrap();
    fs::write(tmp.path().join("node_modules").join("pkg.md"), "# Package").unwrap();

    let svc = FilesystemService::new();
    let ignored = katana_platform::settings::DEFAULT_IGNORED_DIRECTORIES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            10,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    let paths: Vec<_> = ws
        .tree
        .iter()
        .map(|e| e.path().to_string_lossy().to_string())
        .collect();
    assert!(!paths.iter().any(|p| p.contains("node_modules")));
}

#[test]
fn directories_without_markdown_are_excluded() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("root.md"), "# Root").unwrap();
    fs::create_dir(tmp.path().join("assets")).unwrap();
    fs::write(tmp.path().join("assets").join("image.png"), b"PNG data").unwrap();
    fs::write(tmp.path().join("assets").join("style.css"), "body{}").unwrap();

    let svc = FilesystemService::new();
    let ignored = katana_platform::settings::DEFAULT_IGNORED_DIRECTORIES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            10,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    let paths: Vec<_> = ws
        .tree
        .iter()
        .map(|e| e.path().to_string_lossy().to_string())
        .collect();
    assert!(!paths.iter().any(|p| p.contains("assets")));
}

#[test]
fn non_markdown_files_at_root_are_excluded() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("README.md"), "# Read").unwrap();
    fs::write(tmp.path().join("config.toml"), "[config]").unwrap();
    fs::write(tmp.path().join("script.sh"), "#!/bin/bash").unwrap();

    let svc = FilesystemService::new();
    let ignored = katana_platform::settings::DEFAULT_IGNORED_DIRECTORIES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            10,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    let paths: Vec<_> = ws
        .tree
        .iter()
        .map(|e| e.path().to_string_lossy().to_string())
        .collect();
    assert!(!paths.iter().any(|p| p.contains("config.toml")));
    assert!(!paths.iter().any(|p| p.contains("script.sh")));
    assert!(paths.iter().any(|p| p.contains("README.md")));
}

#[test]
fn nested_subdirectory_with_markdown_is_included() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("root.md"), "# Root").unwrap();
    fs::create_dir_all(tmp.path().join("docs").join("deep")).unwrap();
    fs::write(
        tmp.path().join("docs").join("deep").join("spec.md"),
        "# Spec",
    )
    .unwrap();

    let svc = FilesystemService::new();
    let ignored = katana_platform::settings::DEFAULT_IGNORED_DIRECTORIES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            10,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    fn find_dir(tree: &[katana_core::workspace::TreeEntry], name: &str) -> bool {
        tree.iter().any(|e| match e {
            katana_core::workspace::TreeEntry::Directory { path, children } => {
                path.file_name().and_then(|n| n.to_str()) == Some(name) || find_dir(children, name)
            }
            _ => false,
        })
    }
    assert!(find_dir(&ws.tree, "docs"));
    assert!(find_dir(&ws.tree, "deep"));
}
