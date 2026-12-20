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
            Err(error) if storage_unavailable(&error) => {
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

fn storage_unavailable(error: &PersistentCacheError) -> bool {
    match error {
        PersistentCacheError::Capacity | PersistentCacheError::Corrupt => true,
        PersistentCacheError::Io(error) => matches!(
            error.kind(),
            std::io::ErrorKind::StorageFull
                | std::io::ErrorKind::QuotaExceeded
                | std::io::ErrorKind::ReadOnlyFilesystem
        ),
        _ => false,
    }
}
