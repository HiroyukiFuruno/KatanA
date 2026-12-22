use super::source::DocumentSurfaceSource;
use super::types::{DocumentFailure, DocumentFailureLayer};
use super::worker_cancellation::DocumentWorkerCancellation;
use super::worker_support::{failure, office_worker_executable};
use katana_document_viewer::{
    DocumentSession, DocumentSessionError, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficeWorkerConfig, PersistentCacheError, PersistentDocumentCache,
    ViewerSource,
};

pub(super) struct OfficeOpen<'a> {
    pub source: &'a DocumentSurfaceSource,
    pub viewport: DocumentViewport,
    pub cancellation: &'a DocumentWorkerCancellation,
}

impl OfficeOpen<'_> {
    pub(super) fn open(
        &self,
        document: OfficeDocumentSource,
    ) -> Result<Option<DocumentSession>, DocumentFailure> {
        let worker = OfficeWorkerConfig::new(office_worker_executable(self.source)?);
        if document.format != OfficeDocumentFormat::Xlsx
            && let Some(cache) = &self.source.conversion_cache
        {
            return cache.with_cache(|store| match store {
                Some(cache) => self.cached(document, worker, cache),
                None => self.direct(document, worker),
            });
        }
        self.direct(document, worker)
    }

    fn direct(
        &self,
        document: OfficeDocumentSource,
        worker: OfficeWorkerConfig,
    ) -> Result<Option<DocumentSession>, DocumentFailure> {
        let result = DocumentSession::open_office_with_cancellation(
            document,
            worker,
            self.viewport,
            self.cancellation.office(),
        );
        super::worker_session::opened(self.source, result)
    }

    fn cached(
        &self,
        document: OfficeDocumentSource,
        worker: OfficeWorkerConfig,
        cache: PersistentDocumentCache,
    ) -> Result<Option<DocumentSession>, DocumentFailure> {
        let result = DocumentSession::open_office_with_conversion_cache(
            document,
            worker.clone(),
            self.viewport,
            cache,
            Some(self.cancellation.office()),
        );
        match result {
            Ok(session) => Ok(Some(session)),
            Err(PersistentCacheError::Office(error)) => {
                super::worker_session::opened(self.source, Err(DocumentSessionError::Office(error)))
            }
            Err(error) if self.cancellation.is_cancelled() => {
                tracing::debug!(%error, "Office conversion interrupted");
                Ok(None)
            }
            Err(error) if storage_unavailable(&error, &worker.executable) => {
                tracing::warn!(%error, "Reopening without temporary Office storage");
                self.retry(worker)
            }
            Err(error) => Err(failure(
                self.source,
                "open",
                DocumentFailureLayer::KdvWorker,
                error,
            )),
        }
    }

    fn retry(
        &self,
        worker: OfficeWorkerConfig,
    ) -> Result<Option<DocumentSession>, DocumentFailure> {
        /* WHY: 大きな文書を二重に保持せず、保存失敗時だけ同じ原本を検証し直す。 */
        let mut current =
            DocumentSurfaceSource::local_with_cancellation(&self.source.owner_path, || {
                self.cancellation.is_cancelled()
            })?;
        if &current == self.source
            && let ViewerSource::Office(document) = current.take_viewer_source()?
        {
            return self.direct(document, worker);
        }
        Err(failure(
            self.source,
            "reopen",
            DocumentFailureLayer::SourceIntake,
            "Office source changed",
        ))
    }
}

fn storage_unavailable(error: &PersistentCacheError, worker: &std::path::Path) -> bool {
    match error {
        PersistentCacheError::Capacity | PersistentCacheError::Corrupt => true,
        /* WHY: 保存先の消失とワーカー自体の欠落は同じ NotFound になる。
        実行ファイルがある場合も、再変換前に原本の一致を再確認する。 */
        PersistentCacheError::Io(error) if error.kind() == std::io::ErrorKind::NotFound => {
            worker.is_file()
        }
        PersistentCacheError::Io(error) => matches!(
            error.kind(),
            std::io::ErrorKind::StorageFull
                | std::io::ErrorKind::QuotaExceeded
                | std::io::ErrorKind::ReadOnlyFilesystem
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_office_worker_is_not_a_recoverable_cache_miss() {
        let root = tempfile::tempdir().expect("worker directory");
        let missing = root.path().join("kdv-office-worker");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../scripts/screenshot/fixtures/v0-22-38-multi-format/representative.pptx");
        let mut source = DocumentSurfaceSource::local(&path).expect("read PPTX");
        let ViewerSource::Office(document) = source.take_viewer_source().expect("validate PPTX")
        else {
            panic!("Office input");
        };
        let cache = PersistentDocumentCache::new(root.path().join("cache"), 1024, "test".into())
            .expect("empty cache");
        let result = katana_document_viewer::PersistentOfficeViewerSession::open(
            document,
            OfficeWorkerConfig::new(missing.clone()),
            cache,
        );
        let error = result.err().expect("worker unavailable");
        assert!(
            matches!(&error, PersistentCacheError::Io(e) if e.kind() == std::io::ErrorKind::NotFound)
        );
        assert!(!storage_unavailable(&error, &missing));
    }
}
