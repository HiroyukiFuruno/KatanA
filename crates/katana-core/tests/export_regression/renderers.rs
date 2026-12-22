use katana_core::markdown::{
    DiagramBlock, DiagramRenderer, DiagramResult, DiagramRuntimeAssetKind, DiagramRuntimeAssetOps,
    ExportFormat, ExportInput, ExporterTrait, ImageExporter, MarkdownError, MarkdownRenderOps,
    PdfExporter, RenderOutput,
};
use std::collections::HashSet;
use std::sync::Mutex;

fn do_pdf_export(markdown: &str, output: &std::path::Path) {
    PdfExporter
        .export(&ExportInput {
            format: ExportFormat::Pdf,
            markdown_source: markdown.to_string(),
            source_path: output.with_extension("md"),
            output_path: output.to_path_buf(),
            config: Default::default(),
        })
        .unwrap();
}

fn do_image_export(markdown: &str, output: &std::path::Path) {
    ImageExporter
        .export(&ExportInput {
            format: image_export_format(output),
            markdown_source: markdown.to_string(),
            source_path: output.with_extension("md"),
            output_path: output.to_path_buf(),
            config: Default::default(),
        })
        .unwrap();
}

fn image_export_format(output: &std::path::Path) -> ExportFormat {
    match output
        .extension()
        .and_then(|it| it.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => ExportFormat::Jpeg,
        _ => ExportFormat::Png,
    }
}

static RENDER_ENV_LOCK: Mutex<()> = Mutex::new(());

fn mermaid_runtime_is_missing() -> bool {
    DiagramRuntimeAssetOps::find_path(DiagramRuntimeAssetKind::Mermaid).is_none()
}

struct DummyRenderer;

impl DiagramRenderer for DummyRenderer {
    fn render(&self, block: &DiagramBlock) -> DiagramResult {
        DiagramResult::Ok(format!(
            "<div class=\"katana-diagram\">Dummy Diagram {}</div>",
            block.source.trim()
        ))
    }
}

fn render_with_missing_diagram_assets(source: &str) -> Result<RenderOutput, MarkdownError> {
    let _guard = RENDER_ENV_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("MERMAID_JS", dir.path().join("missing-mermaid.min.js")) };
    unsafe { std::env::set_var("DRAWIO_JS", dir.path().join("missing-drawio.min.js")) };
    let output = MarkdownRenderOps::render_with_katana_renderer(source);
    unsafe { std::env::remove_var("MERMAID_JS") };
    unsafe { std::env::remove_var("DRAWIO_JS") };
    output
}
