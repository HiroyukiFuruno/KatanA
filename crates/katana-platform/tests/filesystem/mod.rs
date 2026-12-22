use katana_core::workspace::TreeEntry;
use katana_platform::FilesystemService;
use std::fs;
use tempfile::TempDir;

fn setup_workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("README.md"), "# Workspace").unwrap();
    fs::write(dir.path().join("spec.md"), "## Spec").unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs").join("arch.md"), "## Architecture").unwrap();
    dir
}

#[test]
fn open_valid_workspace_returns_workspace() {
    let tmp = setup_workspace();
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
    assert_eq!(ws.root, tmp.path());
    assert!(!ws.tree.is_empty());
}

#[test]
fn open_invalid_workspace_returns_error() {
    let svc = FilesystemService::new();
    let result = svc.open_workspace(
        "/nonexistent/path/that/does/not/exist",
        &[],
        10,
        &["md".to_string()],
        &[],
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        &std::collections::HashSet::new(),
    );
    assert!(result.is_err());
}

#[test]
fn load_document_reads_content() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("test.md");
    fs::write(&path, "# Hello World").unwrap();
    let svc = FilesystemService::new();
    let doc = svc.load_document(&path).unwrap();
    assert_eq!(doc.buffer, "# Hello World");
    assert!(!doc.is_dirty);
}

#[test]
fn save_document_writes_buffer_and_marks_clean() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("doc.md");
    fs::write(&path, "original").unwrap();
    let svc = FilesystemService::new();
    let mut doc = svc.load_document(&path).unwrap();
    doc.update_buffer("# Updated Content");
    assert!(doc.is_dirty);
    svc.save_document(&mut doc).unwrap();
    assert!(!doc.is_dirty);
    assert_eq!(fs::read_to_string(&path).unwrap(), "# Updated Content");
}

#[test]
fn edit_without_explicit_save_does_not_change_disk() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("doc.md");
    fs::write(&path, "original").unwrap();
    let svc = FilesystemService::new();
    let mut doc = svc.load_document(&path).unwrap();
    doc.update_buffer("edited but not saved");
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
}

#[test]
fn load_nonexistent_document_returns_error() {
    let svc = FilesystemService::new();
    let result = svc.load_document("/this/does/not/exist.md");
    assert!(result.is_err());
}

#[test]
fn hidden_directories_with_markdown_are_included() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("visible.md"), "# Visible").unwrap();
    fs::write(tmp.path().join(".hidden.md"), "# Hidden").unwrap();
    fs::create_dir(tmp.path().join(".config")).unwrap();
    fs::write(tmp.path().join(".config").join("notes.md"), "# Notes").unwrap();
    fs::create_dir(tmp.path().join(".cache")).unwrap();
    fs::write(tmp.path().join(".cache").join("data.bin"), b"binary").unwrap();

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

    let all_paths = collect_all_paths(&ws.tree);
    assert!(all_paths.iter().any(|p| p.contains("visible.md")));
    assert!(all_paths.iter().any(|p| p.contains(".hidden.md")));
    assert!(all_paths.iter().any(|p| p.contains(".config")));
    assert!(!all_paths.iter().any(|p| p.contains(".cache")));
}

fn collect_all_paths(tree: &[katana_core::workspace::TreeEntry]) -> Vec<String> {
    let mut paths = Vec::new();
    for entry in tree {
        paths.push(entry.path().to_string_lossy().to_string());
        if let katana_core::workspace::TreeEntry::Directory { children, .. } = entry {
            paths.extend(collect_all_paths(children));
        }
    }
    paths
}

#[path = "scan_limits.rs"]
mod scan_limits;
#[path = "workspace_tree.rs"]
mod workspace_tree;
