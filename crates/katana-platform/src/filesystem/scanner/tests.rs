use super::*;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[test]
fn test_has_any_visible_with_empty_extension() {
    assert_extension_visibility();
    assert_directory_extension_visibility();
}

fn assert_extension_visibility() {
    let file_with_no_ext = TreeEntry::File {
        path: PathBuf::from("no_extension_file"),
    };
    let file_with_ext = TreeEntry::File {
        path: PathBuf::from("file.md"),
    };

    let visible_exts_without_empty = vec!["md".to_string()];
    assert!(!ScannerOps::has_any_visible(
        std::slice::from_ref(&file_with_no_ext),
        &visible_exts_without_empty
    ));
    assert!(ScannerOps::has_any_visible(
        std::slice::from_ref(&file_with_ext),
        &visible_exts_without_empty
    ));

    let visible_exts_with_empty = vec!["md".to_string(), "".to_string()];
    assert!(ScannerOps::has_any_visible(
        std::slice::from_ref(&file_with_no_ext),
        &visible_exts_with_empty
    ));
}

fn assert_directory_extension_visibility() {
    let visible_exts_without_empty = vec!["md".to_string()];
    let visible_exts_with_empty = vec!["md".to_string(), "".to_string()];
    let file_with_no_ext = TreeEntry::File {
        path: PathBuf::from("no_extension_file"),
    };
    let dir = TreeEntry::Directory {
        path: PathBuf::from("dir"),
        children: vec![file_with_no_ext],
    };
    assert!(!ScannerOps::has_any_visible(
        std::slice::from_ref(&dir),
        &visible_exts_without_empty
    ));
    assert!(ScannerOps::has_any_visible(
        &[dir],
        &visible_exts_with_empty
    ));
}

#[test]
fn test_scan_directory_empty_extension() {
    use std::fs;
    use tempfile::tempdir;

    let dir = tempdir().unwrap();
    fs::write(dir.path().join("no_ext_file"), "test").unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let memory = std::collections::HashSet::new();
    assert_scan_directory(dir.path(), &cancel, &memory, "", 1);
    assert_scan_directory(dir.path(), &cancel, &memory, "md", 0);
}

#[test]
fn regression_extensionless_excludes_hide_matching_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("keep"), "visible").unwrap();
    std::fs::write(dir.path().join("skip"), "excluded").unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let memory = std::collections::HashSet::new();
    let tree = ScannerOps::scan_directory(
        dir.path(),
        &[],
        10,
        0,
        &[String::new()],
        &["skip".to_string()],
        &cancel,
        &memory,
    )
    .unwrap();

    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].path().file_name().unwrap(), "keep");
}

fn assert_scan_directory(
    path: &std::path::Path,
    cancel: &Arc<AtomicBool>,
    memory: &std::collections::HashSet<std::path::PathBuf>,
    extension: &str,
    expected: usize,
) {
    const MAX_DEPTH: usize = 10;
    let extensions = vec![extension.to_string()];
    let tree =
        ScannerOps::scan_directory(path, &[], MAX_DEPTH, 0, &extensions, &[], cancel, memory)
            .unwrap();
    assert_eq!(tree.len(), expected);
    if expected == 1 {
        assert_eq!(tree[0].path().file_name().unwrap(), "no_ext_file");
    }
}

#[test]
fn test_natural_sort_ordering() {
    let mut entries = [
        TreeEntry::File {
            path: PathBuf::from("v0-1-0"),
        },
        TreeEntry::File {
            path: PathBuf::from("v0-10-0"),
        },
        TreeEntry::File {
            path: PathBuf::from("v0-2-0"),
        },
        TreeEntry::File {
            path: PathBuf::from("a"),
        },
        TreeEntry::File {
            path: PathBuf::from("a1"),
        },
        TreeEntry::File {
            path: PathBuf::from("a10"),
        },
        TreeEntry::File {
            path: PathBuf::from("a2"),
        },
    ];
    assert_natural_order(&mut entries);
}

fn assert_natural_order(entries: &mut [TreeEntry]) {
    entries.sort_by(ScannerOps::compare_entries);
    let names: Vec<String> = entries
        .iter()
        .map(|entry| entry.path().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        names,
        vec!["a", "a1", "a2", "a10", "v0-1-0", "v0-2-0", "v0-10-0"]
    );
}

#[test]
fn test_natural_sort_edge_cases() {
    use std::cmp::Ordering;

    let a = TreeEntry::File {
        path: PathBuf::from("a"),
    };
    let a_duplicate = TreeEntry::File {
        path: PathBuf::from("a"),
    };
    assert_eq!(
        ScannerOps::compare_entries(&a, &a_duplicate),
        Ordering::Equal
    );

    let a10 = TreeEntry::File {
        path: PathBuf::from("a10"),
    };
    let a1 = TreeEntry::File {
        path: PathBuf::from("a1"),
    };
    assert_eq!(ScannerOps::compare_entries(&a10, &a1), Ordering::Greater);
    assert_eq!(ScannerOps::compare_entries(&a1, &a10), Ordering::Less);

    let ab = TreeEntry::File {
        path: PathBuf::from("ab"),
    };
    assert_eq!(ScannerOps::compare_entries(&a, &ab), Ordering::Less);
    assert_eq!(ScannerOps::compare_entries(&ab, &a), Ordering::Greater);
}
