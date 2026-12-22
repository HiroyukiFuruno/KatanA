#[cfg(test)]
pub(super) fn read_bounded(
    path: &Path,
    format: Option<BinaryDocumentFormat>,
) -> Result<Vec<u8>, DocumentFailure> {
    read_bounded_with_limit(
        path,
        format,
        katana_core::document_source::MAX_BINARY_DOCUMENT_BYTES,
    )
}

#[cfg(test)]
pub(super) fn read_bounded_with_limit(
    path: &Path,
    format: Option<BinaryDocumentFormat>,
    limit: usize,
) -> Result<Vec<u8>, DocumentFailure> {
    let started_at = std::time::Instant::now();
    let file = std::fs::File::open(path)
        .map_err(|error| DocumentFailure::intake("read", path, format, error.to_string()))?;
    let opened_at = std::time::Instant::now();
    let result = opened_file_capacity(file.metadata(), path, format, limit.saturating_add(1))
        .and_then(|capacity| read_limited(file, path, format, limit, capacity));
    super::debug_log::DebugLog::write(
        "document_file_read",
        format_args!(
            "open_ms={} read_ms={} success={} path={}",
            opened_at.duration_since(started_at).as_millis(),
            opened_at.elapsed().as_millis(),
            result.is_ok(),
            path.display()
        ),
    );
    result
}

pub(super) fn read_limited(
    reader: impl Read,
    path: &Path,
    format: Option<BinaryDocumentFormat>,
    limit: usize,
    capacity: usize,
) -> Result<Vec<u8>, DocumentFailure> {
    let read_limit = limit.checked_add(1).ok_or_else(|| {
        DocumentFailure::intake(
            "validate size",
            path,
            format,
            "document size limit cannot include an overflow sentinel",
        )
    })?;
    let mut bytes = source_buffer(capacity.min(read_limit), path, format)?;
    reader
        .take(read_limit as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| DocumentFailure::intake("read", path, format, error.to_string()))?;
    enforce_size_limit(path, format, bytes.len(), limit)?;
    Ok(bytes)
}

pub(super) fn opened_file_capacity(
    metadata: std::io::Result<std::fs::Metadata>,
    path: &Path,
    format: Option<BinaryDocumentFormat>,
    read_limit: usize,
) -> Result<usize, DocumentFailure> {
    let metadata = metadata
        .map_err(|error| DocumentFailure::intake("read", path, format, error.to_string()))?;
    Ok(if metadata.is_file() {
        metadata.len().min(read_limit as u64) as usize
    } else {
        0
    })
}

fn source_buffer(
    capacity: usize,
    path: &Path,
    format: Option<BinaryDocumentFormat>,
) -> Result<Vec<u8>, DocumentFailure> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(capacity)
        .map_err(|error| DocumentFailure::intake("read", path, format, error.to_string()))?;
    Ok(bytes)
}

pub(super) fn enforce_remote_size(
    uri: &str,
    format: Option<BinaryDocumentFormat>,
    actual: usize,
) -> Result<(), DocumentFailure> {
    let limit = katana_core::document_source::MAX_BINARY_DOCUMENT_BYTES;
    if actual <= limit {
        return Ok(());
    }
    Err(DocumentFailure::source_intake(
        "validate size",
        uri,
        format,
        format!("document is {actual} bytes; limit is {limit} bytes"),
    ))
}

pub(super) fn enforce_size_limit(
    path: &Path,
    format: Option<BinaryDocumentFormat>,
    actual: usize,
    limit: usize,
) -> Result<(), DocumentFailure> {
    if actual <= limit {
        return Ok(());
    }
    Err(DocumentFailure::intake(
        "validate size",
        path,
        format,
        format!("document is {actual} bytes; limit is {limit} bytes"),
    ))
}
