use super::super::source_io::{enforce_remote_size, revision};
use super::super::types::DocumentFailure;
use super::DocumentSurfaceSource;
use katana_core::document_source::BinaryDocumentFormat;
use std::path::PathBuf;

impl DocumentSurfaceSource {
    pub(crate) fn remote(
        uri: String,
        content_type: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<Self, DocumentFailure> {
        let started_at = std::time::Instant::now();
        let owner_path = PathBuf::from(uri.clone());
        let path = url::Url::parse(&uri)
            .ok()
            .map(|url| PathBuf::from(url.path()))
            .unwrap_or_default();
        let format_hint = BinaryDocumentFormat::from_path(&path);
        enforce_remote_size(&uri, format_hint, bytes.len())?;
        let format =
            BinaryDocumentFormat::detect(&path, content_type, &bytes).map_err(|error| {
                DocumentFailure::source_intake(
                    "classify",
                    uri.clone(),
                    format_hint,
                    error.to_string(),
                )
            })?;
        let source = Self {
            uri,
            owner_path,
            format,
            mime: format.mime().to_owned(),
            revision: revision(&bytes),
            bytes,
            _intake_memory: None,
            conversion_cache: None,
        };
        source.log_remote_intake(started_at);
        Ok(source)
    }
    fn log_remote_intake(&self, started_at: std::time::Instant) {
        super::super::debug_log::DebugLog::write(
            "document_source_intake",
            format_args!(
                "kind=remote format={} bytes={} elapsed_ms={} uri={}",
                self.format.extension(),
                self.bytes.len(),
                started_at.elapsed().as_millis(),
                self.uri
            ),
        );
    }
}
