use super::*;

#[test]
fn filesystem_service_default_works() {
    let svc: FilesystemService = Default::default();
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("note.md"), "# Note").unwrap();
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
    assert!(!ws.tree.is_empty());
}

#[test]
fn test_scan_directory_respects_max_depth() {
    let svc = FilesystemService::new();
    let tmp = tempfile::TempDir::new().unwrap();
    let dir1 = tmp.path().join("dir1");
    fs::create_dir(&dir1).unwrap();
    let dir2 = dir1.join("dir2");
    fs::create_dir(&dir2).unwrap();
    fs::write(dir1.join("file1.md"), "# File 1").unwrap();
    fs::write(dir2.join("file2.md"), "# File 2").unwrap();

    let ignored = vec![];
    let cancel_token = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

    let ws = svc
        .open_workspace(
            tmp.path(),
            &ignored,
            2,
            &["md".to_string(), "markdown".to_string(), "mdx".to_string()],
            &[],
            cancel_token.clone(),
            &std::collections::HashSet::new(),
        )
        .unwrap();

    fn find_dir(entries: &[TreeEntry], name: &str) -> bool {
        entries.iter().any(|e| match e {
            TreeEntry::Directory { path, children } => {
                path.file_name().and_then(|n| n.to_str()) == Some(name) || find_dir(children, name)
            }
            _ => false,
        })
    }
    assert!(find_dir(&ws.tree, "dir1"));
    assert!(!find_dir(&ws.tree, "dir2"));
}
