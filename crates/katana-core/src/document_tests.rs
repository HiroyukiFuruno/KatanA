use super::*;
use std::path::PathBuf;

#[test]
fn test_document_new_empty() {
    let path = PathBuf::from("test.md");
    let doc = Document::new_empty(path.clone());
    assert_eq!(doc.path, path);
    assert!(doc.buffer.is_empty());
    assert!(!doc.is_loaded);
    assert_eq!(doc.last_imported_disk_hash, None);
    assert_eq!(doc.pending_dirty_warning_hash, None);
}

#[test]
fn test_document_new_with_content() {
    let path = PathBuf::from("test.md");
    let doc = Document::new(path.clone(), "hello");
    assert_eq!(doc.path, path);
    assert_eq!(doc.buffer, "hello");
    assert!(!doc.is_dirty);
    assert!(doc.is_loaded);
    assert!(doc.last_imported_disk_hash.is_some());
    assert_eq!(doc.pending_dirty_warning_hash, None);
}

#[test]
fn test_document_mark_clean_updates_hash() {
    let mut doc = Document::new("test.md", "hello");
    doc.update_buffer("world");
    assert!(doc.is_dirty);
    doc.mark_clean();
    assert!(!doc.is_dirty);
    assert_eq!(
        doc.last_imported_disk_hash,
        Some(DocumentOps::compute_hash("world"))
    );
    assert_eq!(doc.pending_dirty_warning_hash, None);
}

#[test]
fn document_revisions_change_only_for_new_content() {
    let mut doc = Document::new("test.md", "hello");
    doc.update_buffer("hello");
    assert_eq!(doc.revision, 0);
    assert_eq!(doc.saved_revision, 0);
    doc.update_buffer("world");
    assert_eq!(doc.revision, 1);
    assert_eq!(doc.saved_revision, 0);
    doc.mark_clean();
    assert_eq!(doc.saved_revision, 1);
}

#[test]
fn replace_from_disk_keeps_document_state_in_sync_with_saved_content() {
    let mut doc = Document::new("index.html", "initial");
    doc.update_buffer("unsaved edit");
    doc.pending_dirty_warning_hash = Some(42);
    assert!(doc.replace_from_disk("external update".to_string()));
    assert_eq!(doc.buffer, "external update");
    assert!(!doc.is_dirty);
    assert_eq!(doc.revision, 2);
    assert_eq!(doc.saved_revision, 2);
    assert_eq!(
        doc.last_imported_disk_hash,
        Some(DocumentOps::compute_hash("external update"))
    );
    assert_eq!(doc.pending_dirty_warning_hash, None);
    assert!(!doc.replace_from_disk("external update".to_string()));
}
