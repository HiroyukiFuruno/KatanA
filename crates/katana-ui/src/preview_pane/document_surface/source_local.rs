use std::path::Path;

use katana_core::document_source::{BinaryDocumentFormat, MAX_BINARY_DOCUMENT_BYTES};

use super::super::super::cancellable_read::{CancellableReader, ReadCancellation};
use super::super::super::local_preview_file;
use super::super::debug_log::DebugLog;
use super::super::source_io::{file_url, opened_file_capacity, read_limited, revision};
use super::super::types::DocumentFailure;
use super::super::worker_memory::DOCUMENT_WORKER_MEMORY;
use super::DocumentSurfaceSource;

pub(super) struct SourceLocalOps;

impl SourceLocalOps {
    pub(super) fn load<F: Fn() -> bool>(
        path: &Path,
        cancellation: &ReadCancellation<F>,
    ) -> Result<DocumentSurfaceSource, DocumentFailure> {
        check(cancellation, path, None)?;
        let intake_memory = std::sync::Arc::new(DOCUMENT_WORKER_MEMORY.retain_intake());
        let started_at = std::time::Instant::now();
        let canonical = Self::canonical_path(path)?;
        check(cancellation, &canonical, None)?;
        let canonical_ms = started_at.elapsed().as_millis();
        let format = Self::classify(&canonical)?;
        check(cancellation, &canonical, Some(format))?;
        let bytes = Self::read(&canonical, Some(format), cancellation)?;
        let read_ms = started_at.elapsed().as_millis();
        Self::validate(&canonical, format, &bytes, cancellation)?;
        let validate_ms = started_at.elapsed().as_millis();
        let uri = file_url(&canonical, format)?;
        check(cancellation, &canonical, Some(format))?;
        let revision = revision(&bytes);
        check(cancellation, &canonical, Some(format))?;
        let source = DocumentSurfaceSource {
            uri,
            owner_path: path.to_path_buf(),
            format,
            mime: format.mime().to_owned(),
            revision,
            bytes,
            _intake_memory: Some(intake_memory),
            conversion_cache: None,
        };
        Self::log_intake(&source, started_at, canonical_ms, read_ms, validate_ms);
        Ok(source)
    }
    fn canonical_path(path: &Path) -> Result<std::path::PathBuf, DocumentFailure> {
        path.canonicalize()
            .map_err(|error| DocumentFailure::intake("canonicalize", path, None, error.to_string()))
    }

    fn classify(canonical: &Path) -> Result<BinaryDocumentFormat, DocumentFailure> {
        BinaryDocumentFormat::from_path(canonical).ok_or_else(|| {
            DocumentFailure::intake(
                "classify",
                canonical,
                None,
                "document extension is not supported",
            )
        })
    }
    fn validate<F: Fn() -> bool>(
        canonical: &Path,
        format: BinaryDocumentFormat,
        bytes: &[u8],
        cancellation: &ReadCancellation<F>,
    ) -> Result<(), DocumentFailure> {
        check(cancellation, canonical, Some(format))?;
        BinaryDocumentFormat::detect(canonical, Some(format.mime()), bytes).map_err(|error| {
            DocumentFailure::intake("validate", canonical, Some(format), error.to_string())
        })?;
        check(cancellation, canonical, Some(format))?;
        Ok(())
    }
    fn log_intake(
        source: &DocumentSurfaceSource,
        started_at: std::time::Instant,
        canonical_ms: u128,
        read_ms: u128,
        validate_ms: u128,
    ) {
        DebugLog::write(
            "document_source_intake",
            format_args!(
                "kind=local format={} bytes={} elapsed_ms={} canonical_ms={} read_ms={} validate_ms={} pid={} timestamp_unix_us={} revision={} uri={}",
                source.format.extension(),
                source.bytes.len(),
                started_at.elapsed().as_millis(),
                canonical_ms,
                read_ms.saturating_sub(canonical_ms),
                validate_ms.saturating_sub(read_ms),
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |time| time.as_micros()),
                source.revision,
                source.uri
            ),
        );
    }

    fn read<F: Fn() -> bool>(
        canonical: &Path,
        format: Option<BinaryDocumentFormat>,
        cancellation: &ReadCancellation<F>,
    ) -> Result<Vec<u8>, DocumentFailure> {
        let started_at = std::time::Instant::now();
        check(cancellation, canonical, format)?;
        let file = local_preview_file::open(canonical, MAX_BINARY_DOCUMENT_BYTES, cancellation)
            .map_err(|error| {
                DocumentFailure::intake("read", canonical, format, error.to_string())
            })?;
        let opened_at = std::time::Instant::now();
        check(cancellation, canonical, format)?;
        let capacity = opened_file_capacity(
            file.metadata(),
            canonical,
            format,
            MAX_BINARY_DOCUMENT_BYTES.saturating_add(1),
        )?;
        check(cancellation, canonical, format)?;
        let result = read_limited(
            CancellableReader::new(file, cancellation),
            canonical,
            format,
            MAX_BINARY_DOCUMENT_BYTES,
            capacity,
        );
        Self::log_read(canonical, started_at, opened_at, result.is_ok());
        let bytes = result?;
        check(cancellation, canonical, format)?;
        Ok(bytes)
    }

    fn log_read(
        canonical: &Path,
        started_at: std::time::Instant,
        opened_at: std::time::Instant,
        success: bool,
    ) {
        DebugLog::write(
            "document_file_read",
            format_args!(
                "open_ms={} read_ms={} success={} path={}",
                opened_at.duration_since(started_at).as_millis(),
                opened_at.elapsed().as_millis(),
                success,
                canonical.display()
            ),
        );
    }
}

fn check<F: Fn() -> bool>(
    cancellation: &ReadCancellation<F>,
    path: &Path,
    format: Option<BinaryDocumentFormat>,
) -> Result<(), DocumentFailure> {
    cancellation
        .check()
        .map_err(|error| DocumentFailure::intake("read", path, format, error.to_string()))
}
