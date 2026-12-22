#[test]
fn pdf_export_writes_native_pdf_without_chromium() {
    assert!(PdfExporter.is_available());
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("document.pdf");

    do_pdf_export(sample_export_markdown(), &output);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.ends_with(b"%%EOF\n"));
    assert!(bytes.len() > 1024);
}

#[test]
fn pdf_export_splits_long_document_into_pages() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("document.pdf");

    do_pdf_export(&long_export_markdown(), &output);

    let bytes = std::fs::read(&output).unwrap();
    let page_count = pdf_page_count(&bytes);
    assert!(
        page_count > 1,
        "long native PDF export must keep paginated output instead of one tall page"
    );
}

#[test]
fn image_export_writes_native_png_without_chromium() {
    assert!(ImageExporter.is_available());
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("document.png");

    do_image_export(sample_export_markdown(), &output);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
    assert!(bytes.len() > 1024);
}

#[test]
fn image_export_keeps_rendered_diagram_without_chromium() {
    let _guard = RENDER_ENV_LOCK.lock().unwrap();
    if mermaid_runtime_is_missing() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("document.png");

    do_image_export(sample_export_markdown(), &output);

    let image = image::open(&output).unwrap().to_rgba8();
    assert!(
        image
            .pixels()
            .any(|pixel| pixel[3] > 0 && pixel[0] < 245 && pixel[1] < 245 && pixel[2] < 245),
        "native image export must include rendered diagram pixels"
    );
}

#[test]
fn image_export_writes_native_jpeg_without_chromium() {
    assert!(ImageExporter.is_available());
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("document.jpeg");

    do_image_export(sample_export_markdown(), &output);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(&[0xFF, 0xD8, 0xFF]));
    assert!(bytes.ends_with(&[0xFF, 0xD9]));
    assert!(bytes.len() > 1024);
}

#[test]
fn sample_mermaid_exports_html_pdf_png_and_jpeg_without_chromium() {
    let _guard = RENDER_ENV_LOCK.lock().unwrap();
    if mermaid_runtime_is_missing() {
        return;
    }
    let output = MarkdownRenderOps::render_with_katana_renderer(include_str!(
        "../../../../assets/fixtures/sample_mermaid.md"
    ))
    .unwrap();
    let raw_mermaid_count = output.html.matches("language-mermaid").count();
    assert!((1..=2).contains(&raw_mermaid_count));
    assert!(output.html.contains("zenuml"));
    assert!(!output.html.contains("katana-diagram-error"));
    assert!(
        output.html.matches("<svg").count() >= 26,
        "sample export HTML must include the 26 Mermaid SVG diagrams"
    );
    let dir = tempfile::tempdir().unwrap();

    let markdown = include_str!("../../../../assets/fixtures/sample_mermaid.md");
    do_pdf_export(markdown, &dir.path().join("sample.pdf"));
    do_image_export(markdown, &dir.path().join("sample.png"));
    do_image_export(markdown, &dir.path().join("sample.jpeg"));

    assert!(
        std::fs::metadata(dir.path().join("sample.pdf"))
            .unwrap()
            .len()
            > 1024
    );
    assert!(
        std::fs::metadata(dir.path().join("sample.png"))
            .unwrap()
            .len()
            > 1024
    );
    assert!(
        std::fs::metadata(dir.path().join("sample.jpeg"))
            .unwrap()
            .len()
            > 1024
    );
}
