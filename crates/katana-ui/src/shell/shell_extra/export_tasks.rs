use super::*;

#[test]
fn export_as_html_creates_task_with_open_on_complete() {
    let mut app = make_app();
    let dir = tempfile::tempdir().unwrap();
    let md_path = dir.path().join("hello.md");
    std::fs::write(&md_path, "# Integration Test").unwrap();
    app.handle_select_document(md_path.clone(), true);

    app.export_as_html(&egui::Context::default(), "# Integration Test", &md_path);

    assert_eq!(
        app.export_tasks.len(),
        1,
        "must push exactly one ExportTask"
    );
    let task = &app.export_tasks[0];
    assert!(
        task.open_on_complete,
        "HTML export must set open_on_complete = true"
    );
    assert!(
        task.filename.ends_with(".html"),
        "filename must be .html, got {}",
        task.filename
    );
}

#[test]
fn export_as_html_thread_produces_html_file_in_tmp() {
    let mut app = make_app();
    let dir = tempfile::tempdir().unwrap();
    let md_path = dir.path().join("real_doc.md");
    std::fs::write(&md_path, "# Real Document\n\nParagraph content.").unwrap();
    app.handle_select_document(md_path.clone(), true);

    app.export_as_html(
        &egui::Context::default(),
        "# Real Document\n\nParagraph content.",
        &md_path,
    );

    let path = exported_path(&app);
    assert_temporary_path(&path);
    let html = std::fs::read_to_string(&path).unwrap();
    assert!(
        html.to_ascii_lowercase().contains("<!doctype html>"),
        "must be full HTML document"
    );
    assert!(html.contains("Real Document"), "must contain the heading");
    assert!(html.contains("Paragraph content"), "must contain body text");

    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_as_html_thread_uses_current_theme_table_tokens() {
    let mut app = make_app();
    let dir = tempfile::tempdir().unwrap();
    let md_path = dir.path().join("themed_table.md");
    let source = "| Key | Value |\n| --- | --- |\n| Theme | Export |\n";
    std::fs::write(&md_path, source).unwrap();
    app.handle_select_document(md_path.clone(), true);
    set_table_theme();
    app.export_as_html(&egui::Context::default(), source, &md_path);
    katana_core::markdown::DiagramThemeSnapshot::clear_current_override();

    let path = exported_path(&app);
    let html = std::fs::read_to_string(&path).unwrap();

    assert!(
        html.contains("--kdv-table-header:#123456;"),
        "HTML export must use the current viewer table header token: {html}"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_as_html_multiple_calls_create_multiple_tasks() {
    let mut app = make_app();
    let dir = tempfile::tempdir().unwrap();
    let path1 = dir.path().join("doc1.md");
    let path2 = dir.path().join("doc2.md");
    std::fs::write(&path1, "# Doc 1").unwrap();
    std::fs::write(&path2, "# Doc 2").unwrap();
    app.handle_select_document(path1.clone(), true);

    app.export_as_html(&egui::Context::default(), "# Doc 1", &path1);
    app.export_as_html(&egui::Context::default(), "# Doc 2", &path2);

    assert_eq!(
        app.export_tasks.len(),
        2,
        "two exports must create two tasks"
    );

    for task in &app.export_tasks {
        let result = task.rx.recv_timeout(EXPORT_TIMEOUT);
        let path = result.unwrap().unwrap();
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
    }
}

fn exported_path(app: &KatanaApp) -> PathBuf {
    let task = &app.export_tasks[0];
    let path = task
        .rx
        .recv_timeout(EXPORT_TIMEOUT)
        .expect("channel must receive within 5s")
        .expect("export must succeed");
    path
}
fn set_table_theme() {
    katana_core::markdown::DiagramThemeSnapshot::set_current_override(
        katana_core::markdown::DiagramThemeOverride {
            name: "table-export-test".to_string(),
            is_dark: true,
            background: "#1e1e1e".to_string(),
            text: "#d4d4d4".to_string(),
            preview_text: "#d4d4d4".to_string(),
            table_border: Some("#334455".to_string()),
            table_header_background: Some("#123456".to_string()),
            table_even_row_background: Some("#223344".to_string()),
        },
    );
}
fn assert_temporary_path(path: &std::path::Path) {
    /* WHY: On Windows, canonicalize() adds \\?\ UNC prefix and short path names
    (RUNNER~1) remain unresolved in generated filenames, so starts_with() can
    fail between canonical forms. Comparing parent() is the correct semantic check. */
    let path_parent = path.parent().expect("exported file must have parent");
    let temp = std::env::temp_dir();
    assert!(
        path_parent == temp || path_parent.canonicalize().ok() == temp.canonicalize().ok(),
        "path must be under temp dir, got {} (parent: {}), temp: {}",
        path.display(),
        path_parent.display(),
        temp.display()
    );
    assert!(path.exists(), "HTML file must exist at {}", path.display());
}

const EXPORT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
