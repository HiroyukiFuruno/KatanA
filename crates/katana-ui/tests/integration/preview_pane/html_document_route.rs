use super::*;

#[test]
fn html_document_buffer_does_not_use_static_sections() {
    let mut pane = PreviewPane::default();
    let directory = tempfile::tempdir().expect("temporary HTML workspace");
    let path = directory.path().join("index.html");
    let html = r#"<!doctype html>
<html>
  <body>
    <h1>HTML Title</h1>
    <p><a href="docs.html">Docs</a></p>
    <img src="asset.png" alt="Asset">
    <details><summary>More</summary><p>Details body</p></details>
    <table>
      <tr><th>Name</th><th>State</th></tr>
      <tr><td>KatanA</td><td>Ready</td></tr>
    </table>
  </body>
</html>"#;
    std::fs::write(&path, html).expect("HTML fixture");

    pane.update_html_document_sections(html, &path);

    assert!(pane.sections.is_empty());
}

#[test]
fn kdv_preview_engine_treats_html_path_as_html_document() {
    let engine = PreviewRenderEngine;
    let output = engine
        .render_viewer_output(
            &MarkdownSource {
                content: "<html><body><h1>HTML</h1></body></html>".to_string(),
                document_id: Some("/tmp/index.html".to_string()),
            },
            &PreviewConfig::default(),
        )
        .expect("KDV must accept direct HTML source");

    assert_eq!(DocumentKind::Html, output.input.snapshot.kind);
    assert_eq!(
        std::path::PathBuf::from("/tmp/index.html"),
        output.input.snapshot.source_path
    );
}

#[test]
fn html_preview_surface_is_not_reused_as_markdown_diagram() {
    let mut pane = PreviewPane::default();

    pane.update_html_document_sections(
        "<html><body><h1>HTML</h1></body></html>",
        std::path::Path::new("/tmp/index.html"),
    );

    pane.update_markdown_sections(
        "# Markdown\n```mermaid\ngraph TD; A-->B\n```",
        std::path::Path::new("/tmp/readme.md"),
    );

    assert!(!pane.sections.iter().any(
        |section| matches!(section, RenderedSection::Image { alt, .. } if alt == "KDV HTML preview")
    ));
    assert!(pane.sections.iter().any(
        |section| matches!(section, RenderedSection::Error { kind, .. } if kind == "Mermaid")
    ));
}
