use std::path::Path;

#[test]
fn relative_display_path_uses_workspace_relative_form_for_file() {
    let root = Path::new("workspace_root");
    let source = root.join("docs").join("readme.md");
    assert_eq!(
        super::ExplorerDragUi::relative_display_path(&source, Some(root), false),
        "docs/readme.md"
    );
}

#[test]
fn relative_display_path_appends_slash_for_directories() {
    let root = Path::new("workspace_root");
    let source = root.join("notes");
    assert_eq!(
        super::ExplorerDragUi::relative_display_path(&source, Some(root), true),
        "notes/"
    );
}

#[test]
fn relative_display_path_falls_back_to_workspace_name_when_root_is_target() {
    let root = Path::new("workspace_root");
    assert_eq!(
        super::ExplorerDragUi::relative_display_path(root, Some(root), true),
        "workspace_root/"
    );
}

#[test]
fn relative_display_path_keeps_absolute_without_root() {
    let path = Path::new("tmp/file.md");
    assert_eq!(
        super::ExplorerDragUi::relative_display_path(path, None, false),
        "tmp/file.md"
    );
}

#[test]
fn relative_display_path_does_not_generate_dot_prefix() {
    let root = Path::new("workspace_root");
    let source = root.join("docs").join("readme.md");
    let rel = super::ExplorerDragUi::relative_display_path(&source, Some(root), false);
    assert!(rel == "docs/readme.md");
}

#[test]
fn resolve_drop_target_dir_for_file_to_sibling_file_parent() {
    let source = Path::new("workspace_root").join("notes").join("old.md");
    let hovered = Path::new("workspace_root").join("notes").join("new.md");

    assert!(super::ExplorerDragUi::resolve_drop_target_dir(&source, &hovered, false).is_none());
}

#[test]
fn resolve_drop_target_dir_for_file_to_sibling_directory() {
    let source = Path::new("workspace_root").join("notes").join("old.md");
    let hovered = Path::new("workspace_root").join("docs");

    assert_eq!(
        super::ExplorerDragUi::resolve_drop_target_dir(&source, &hovered, true),
        Some(hovered)
    );
}

#[test]
fn resolve_drop_target_dir_for_directory_into_its_parent_is_none() {
    let source = Path::new("workspace_root").join("notes");
    let hovered = Path::new("workspace_root");

    assert!(super::ExplorerDragUi::resolve_drop_target_dir(&source, hovered, true).is_none());
}

#[test]
fn resolve_drop_target_dir_for_empty_tree_area_uses_parent_directory() {
    let root = Path::new("workspace_root");
    let source = root.join("docs").join("note.md");

    assert_eq!(
        super::ExplorerDragUi::resolve_drop_target_dir_for_empty_tree_area(&source, root),
        Some(root.join("docs"))
    );
}

#[test]
fn resolve_drop_target_dir_for_empty_tree_area_hides_root_level_target() {
    let root = Path::new("workspace_root");
    let source = root.join("notes.md");

    assert!(
        super::ExplorerDragUi::resolve_drop_target_dir_for_empty_tree_area(&source, root).is_none()
    );
}
