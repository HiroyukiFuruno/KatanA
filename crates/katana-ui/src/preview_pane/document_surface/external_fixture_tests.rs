use super::super::source::DocumentSurfaceSource;
use katana_core::document_source::BinaryDocumentFormat;
use katana_document_viewer::{
    DocumentSession, DocumentSessionConfig, DocumentViewport, OfficeWorkerConfig,
};

pub(super) fn document_paths(directory: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut paths = std::fs::read_dir(directory)
        .expect("external fixture directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| BinaryDocumentFormat::from_path(path).is_some())
        .collect::<Vec<_>>();
    paths.sort();
    assert!(!paths.is_empty(), "no supported document fixtures found");
    paths
}
pub(super) fn external_fixture_first_frame(
    path: &std::path::Path,
    worker: &std::path::Path,
) -> Result<String, String> {
    let started_at = std::time::Instant::now();
    let mut source = DocumentSurfaceSource::local(path).map_err(|error| error.details())?;
    let format = source.format;
    let viewer_source = source
        .take_viewer_source()
        .map_err(|error| error.details())?;
    let config = fixture_config(format, worker);
    let mut session = DocumentSession::open(viewer_source, config).map_err(|error| {
        format!("layer=KDV worker operation=open format={format:?} cause={error}")
    })?;
    let frame = session.frame().map_err(|error| {
        format!("layer=KDV surface operation=frame format={format:?} cause={error}")
    })?;
    let result = format!(
        "path={} format={:?} item_count={} active_index={} surface={:?} first_frame_ms={}",
        path.display(),
        frame.format,
        frame.state.item_count,
        frame.state.active_index,
        frame.surface.kind(),
        started_at.elapsed().as_millis()
    );
    session.close();
    Ok(result)
}
fn fixture_config(format: BinaryDocumentFormat, worker: &std::path::Path) -> DocumentSessionConfig {
    const VIEWPORT_WIDTH: u32 = 1_280;
    const VIEWPORT_HEIGHT: u32 = 900;
    let viewport = DocumentViewport::new(VIEWPORT_WIDTH, VIEWPORT_HEIGHT);
    let mut config = DocumentSessionConfig::new(viewport);
    if format != BinaryDocumentFormat::Pdf {
        config = config.office_worker(OfficeWorkerConfig::new(worker.to_path_buf()));
    }
    config
}
