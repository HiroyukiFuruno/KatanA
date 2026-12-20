use katana_core::document_source::{BinaryDocumentFormat, OfficeFontSafetyPolicy};
use katana_document_viewer::{
    BinaryDocumentSource, OfficeDocumentFormat, OfficeDocumentSource, ViewerSource,
    ViewerSourceIdentity,
};
use std::path::{Path, PathBuf};

use super::super::cancellable_read::ReadCancellation;
use super::types::{DocumentFailure, DocumentFailureLayer};
use super::worker_memory::IntakeMemoryLease;

#[path = "source_local.rs"]
mod local;
#[path = "source_remote.rs"]
mod remote;

#[derive(Debug, Clone)]
pub(crate) struct DocumentSurfaceSource {
    pub uri: String,
    pub owner_path: PathBuf,
    pub format: BinaryDocumentFormat,
    pub mime: String,
    pub revision: String,
    bytes: Vec<u8>,
    pub(super) conversion_cache: Option<super::OfficeCache>,
    /* WHY: bytesとその複製・送信結果が解放された後にだけ読込分の返却待機を解除する。 */
    _intake_memory: Option<std::sync::Arc<IntakeMemoryLease>>,
}

impl DocumentSurfaceSource {
    #[cfg(test)]
    pub(crate) fn local(path: &Path) -> Result<Self, DocumentFailure> {
        Self::local_with_cancellation(path, || false)
    }

    pub(super) fn local_with_cancellation(
        path: &Path,
        cancelled: impl Fn() -> bool,
    ) -> Result<Self, DocumentFailure> {
        let cancellation = ReadCancellation::new(cancelled);
        local::SourceLocalOps::load(path, &cancellation)
    }

    pub(super) fn descriptor(&self) -> Self {
        Self {
            uri: self.uri.clone(),
            owner_path: self.owner_path.clone(),
            format: self.format,
            mime: self.mime.clone(),
            revision: self.revision.clone(),
            bytes: Vec::new(),
            _intake_memory: None,
            conversion_cache: None,
        }
    }

    pub(super) const fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub(super) fn take_bytes(&mut self) -> Result<Vec<u8>, DocumentFailure> {
        if self.bytes.is_empty() {
            return Err(DocumentFailure::new(
                DocumentFailureLayer::SourceIntake,
                "read",
                self.uri.clone(),
                Some(self.format),
                "document source bytes are unavailable",
            ));
        }
        Ok(std::mem::take(&mut self.bytes))
    }

    pub(super) fn take_viewer_source(&mut self) -> Result<ViewerSource, DocumentFailure> {
        let identity = ViewerSourceIdentity::new(self.uri.clone(), self.revision.clone());
        let bytes = self.take_bytes()?;
        self.validate_embedded_font_metadata(&bytes)?;
        Ok(match self.format {
            BinaryDocumentFormat::Pdf => ViewerSource::Pdf(BinaryDocumentSource::new(
                identity,
                self.mime.clone(),
                bytes,
            )),
            BinaryDocumentFormat::Docx => {
                self.office_source(identity, bytes, OfficeDocumentFormat::Docx)
            }
            BinaryDocumentFormat::Xlsx => {
                self.office_source(identity, bytes, OfficeDocumentFormat::Xlsx)
            }
            BinaryDocumentFormat::Pptx => {
                self.office_source(identity, bytes, OfficeDocumentFormat::Pptx)
            }
        })
    }

    fn validate_embedded_font_metadata(&self, bytes: &[u8]) -> Result<(), DocumentFailure> {
        /* WHY: local/remote共通のworker引渡し前に、出力先を変え得るフォント名を拒否する。 */
        let started = std::time::Instant::now();
        super::debug_log::DebugLog::write(
            "document_font_validation_begin",
            format_args!("bytes={}", bytes.len()),
        );
        let result = OfficeFontSafetyPolicy::validate(self.format, bytes);
        super::debug_log::DebugLog::write(
            "document_font_validation_end",
            format_args!(
                "elapsed_ms={} success={}",
                started.elapsed().as_millis(),
                result.is_ok()
            ),
        );
        result.map_err(|error| {
            DocumentFailure::source_intake(
                "validate_embedded_fonts",
                self.uri.clone(),
                Some(self.format),
                error.to_string(),
            )
        })
    }

    fn office_source(
        &self,
        identity: ViewerSourceIdentity,
        bytes: Vec<u8>,
        format: OfficeDocumentFormat,
    ) -> ViewerSource {
        ViewerSource::Office(OfficeDocumentSource::new(
            identity,
            format,
            self.mime.clone(),
            bytes,
        ))
    }
}

impl PartialEq for DocumentSurfaceSource {
    fn eq(&self, other: &Self) -> bool {
        self.uri == other.uri
            && self.owner_path == other.owner_path
            && self.format == other.format
            && self.mime == other.mime
            && self.revision == other.revision
    }
}

impl Eq for DocumentSurfaceSource {}

#[cfg(test)]
#[path = "source_memory_tests.rs"]
mod memory_tests;

#[cfg(test)]
#[path = "source_font_safety_tests.rs"]
mod font_safety_tests;
