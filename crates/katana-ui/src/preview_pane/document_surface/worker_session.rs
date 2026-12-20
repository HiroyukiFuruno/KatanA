use katana_document_viewer::{
    DocumentSession, DocumentSessionConfig, DocumentSessionError, DocumentViewport, ViewerSource,
};

use super::source::DocumentSurfaceSource;
use super::types::{DocumentFailure, DocumentFailureLayer};
use super::worker_cancellation::DocumentWorkerCancellation;
use super::worker_support::{INITIAL_VIEWPORT_HEIGHT, INITIAL_VIEWPORT_WIDTH, failure};

pub(super) fn open_session(
    source: &mut DocumentSurfaceSource,
    cancellation: &DocumentWorkerCancellation,
) -> Result<Option<DocumentSession>, DocumentFailure> {
    if cancellation.is_cancelled() {
        return Ok(None);
    }
    let viewer_source = source.take_viewer_source()?;
    log_open_stage(source, "document_viewer_source_ready");
    let viewport = DocumentViewport::new(INITIAL_VIEWPORT_WIDTH, INITIAL_VIEWPORT_HEIGHT);
    /* WHY: 埋め込みフォントの検査中に閉じた文書は変換プロセスを起動しない。 */
    if cancellation.is_cancelled() {
        return Ok(None);
    }
    log_open_stage(source, "document_session_native_open_begin");
    let result = match viewer_source {
        ViewerSource::Office(document) => {
            return super::office_open::OfficeOpen {
                source,
                viewport,
                cancellation,
            }
            .open(document);
        }
        pdf @ ViewerSource::Pdf(_) => {
            DocumentSession::open(pdf, DocumentSessionConfig::new(viewport))
        }
    };
    opened(source, result)
}

fn log_open_stage(source: &DocumentSurfaceSource, stage: &'static str) {
    super::debug_log::DebugLog::write(stage, format_args!("format={}", source.format.extension()));
}

pub(super) fn opened(
    source: &DocumentSurfaceSource,
    result: Result<DocumentSession, DocumentSessionError>,
) -> Result<Option<DocumentSession>, DocumentFailure> {
    match result {
        Ok(session) => Ok(Some(session)),
        Err(DocumentSessionError::Office(error)) if error.is_open_cancelled() => Ok(None),
        Err(error) => Err(failure(
            source,
            "open",
            DocumentFailureLayer::KdvWorker,
            error,
        )),
    }
}

#[cfg(test)]
#[path = "office_cancel_tests.rs"]
mod office_cancel_tests;
