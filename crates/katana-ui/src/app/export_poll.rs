use crate::app_state::*;
use crate::shell::*;
use katana_core::markdown::ExporterTrait;

impl KatanaApp {
    pub(super) fn tool_export_spec(
        ext: &str,
    ) -> (Box<dyn ExporterTrait>, katana_core::markdown::ExportFormat) {
        match ext {
            "pdf" => (
                Box::new(katana_core::markdown::PdfExporter),
                katana_core::markdown::ExportFormat::Pdf,
            ),
            "jpg" | "jpeg" => (
                Box::new(katana_core::markdown::ImageExporter),
                katana_core::markdown::ExportFormat::Jpeg,
            ),
            _ => (
                Box::new(katana_core::markdown::ImageExporter),
                katana_core::markdown::ExportFormat::Png,
            ),
        }
    }
}

pub(crate) trait ExportPoll {
    fn perform_tool_export(
        &mut self,
        source: &str,
        ext: &str,
        output_path: std::path::PathBuf,
        doc_path: &std::path::Path,
    );
    fn poll_export(&mut self, ctx: &egui::Context);
}

impl ExportPoll for KatanaApp {
    fn perform_tool_export(
        &mut self,
        source: &str,
        ext: &str,
        output_path: std::path::PathBuf,
        doc_path: &std::path::Path,
    ) {
        let theme = katana_core::markdown::DiagramThemeSnapshot::current();
        let (filename, rx) = spawn_tool_export(source, ext, output_path, doc_path, theme);
        self.export_tasks.push(ExportTask {
            filename,
            rx,
            open_on_complete: false,
        });
    }

    fn poll_export(&mut self, ctx: &egui::Context) {
        if collect_export_results(self) {
            ctx.request_repaint_after(std::time::Duration::from_millis(EXPORT_POLL_INTERVAL_MS));
        }
    }
}

const EXPORT_POLL_INTERVAL_MS: u64 = 50;

fn collect_export_results(app: &mut KatanaApp) -> bool {
    let mut has_pending = false;
    let mut completed = Vec::new();
    for (i, task) in app.export_tasks.iter().enumerate() {
        match task.rx.try_recv() {
            Ok(result) => completed.push((i, result)),
            Err(std::sync::mpsc::TryRecvError::Empty) => has_pending = true,
            Err(_) => completed.push((i, Err("Export thread disconnected".to_string()))),
        }
    }
    for (i, result) in completed.into_iter().rev() {
        let task = app.export_tasks.remove(i);
        report_export_result(app, task, result);
    }
    has_pending
}

fn report_export_result(
    app: &mut KatanaApp,
    task: ExportTask,
    result: Result<std::path::PathBuf, String>,
) {
    match result {
        Ok(output_path) => report_export_success(app, task, output_path),
        Err(error) => report_export_failure(app, task, error),
    }
}

fn report_export_success(app: &mut KatanaApp, task: ExportTask, output_path: std::path::PathBuf) {
    let ext = output_path
        .extension()
        .map(|e| e.to_string_lossy().to_uppercase())
        .unwrap_or_default();
    let msg = crate::i18n::I18nOps::tf(
        &crate::i18n::I18nOps::get().export.success,
        &[
            ("format", &ext),
            ("path", &output_path.display().to_string()),
        ],
    );
    app.state.layout.status_message = Some((msg, StatusType::Success));
    if task.open_on_complete
        && let Err(e) = open::that(&output_path)
    {
        tracing::warn!("Failed to open {}: {e}", output_path.display());
    }
    tracing::info!(
        "Export complete: {} → {}",
        task.filename,
        output_path.display()
    );
}

fn report_export_failure(app: &mut KatanaApp, task: ExportTask, error: String) {
    let msg = crate::i18n::I18nOps::tf(
        &crate::i18n::I18nOps::get().export.failed,
        &[("format", &task.filename), ("error", &error)],
    );
    app.state.layout.status_message = Some((msg, StatusType::Error));
}

fn spawn_tool_export(
    source: &str,
    ext: &str,
    output_path: std::path::PathBuf,
    doc_path: &std::path::Path,
    theme: katana_core::markdown::DiagramThemeSnapshot,
) -> (
    String,
    std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>,
) {
    let filename = output_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "export".to_string());
    let (tx, rx) = std::sync::mpsc::channel();
    let source = source.to_string();
    let ext = ext.to_string();
    let source_path = doc_path.to_path_buf();
    std::thread::spawn(move || {
        let _ = tx.send(run_tool_export(
            source,
            ext,
            source_path,
            output_path,
            theme,
        ));
    });
    (filename, rx)
}

fn run_tool_export(
    source: String,
    ext: String,
    source_path: std::path::PathBuf,
    output_path: std::path::PathBuf,
    theme: katana_core::markdown::DiagramThemeSnapshot,
) -> Result<std::path::PathBuf, String> {
    let (exporter, format) = KatanaApp::tool_export_spec(&ext);
    let export_input = katana_core::markdown::ExportInput {
        format,
        markdown_source: source,
        source_path,
        output_path,
        config: katana_core::markdown::ExportConfig::with_theme(theme),
    };
    exporter
        .export(&export_input)
        .map(|o| o.output_path)
        .map_err(|e| e.to_string())
}
