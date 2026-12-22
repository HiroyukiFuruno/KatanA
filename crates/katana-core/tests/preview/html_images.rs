#[test]
fn resolve_html_image_relative_path_to_file_uri() {
    let html = r#"<img src="logo.png" alt="Logo">"#;
    let result = ImagePreviewOps::resolve_html_image_paths(html, Path::new("/project/README.md"));
    assert!(
        result.contains("file://"),
        "Relative img src must be resolved to file:// URI, got: {result}"
    );
    assert!(
        result.contains("logo.png"),
        "Resolved path must contain original filename, got: {result}"
    );
}

#[test]
fn resolve_html_image_absolute_url_unchanged() {
    let html = r#"<img src="https://example.com/badge.svg" alt="badge">"#;
    let result = ImagePreviewOps::resolve_html_image_paths(html, Path::new("/project/README.md"));
    assert_eq!(result, html, "Absolute URL must not be modified");
}

#[test]
fn resolve_html_image_file_uri_unchanged() {
    let html = r#"<img src="file:///absolute/path/logo.png" alt="Logo">"#;
    let result = ImagePreviewOps::resolve_html_image_paths(html, Path::new("/project/README.md"));
    assert_eq!(result, html, "file:// URI must not be modified");
}

#[test]
fn resolve_html_image_absolute_path_unchanged() {
    let html = r#"<img src="/usr/share/image.png" alt="img">"#;
    let result = ImagePreviewOps::resolve_html_image_paths(html, Path::new("/project/README.md"));
    assert_eq!(result, html, "Absolute path must not be modified");
}

#[test]
fn resolve_html_image_multiple_tags() {
    let html = r#"<img src="a.png" alt="A"><img src="b.png" alt="B">"#;
    let result = ImagePreviewOps::resolve_html_image_paths(html, Path::new("/project/README.md"));
    let file_uri_count = result.matches("file://").count();
    assert_eq!(
        file_uri_count, 2,
        "Both img tags should be resolved, got: {result}"
    );
}
