use std::io::Read;
use std::path::Path;

use katana_core::document_source::BinaryDocumentFormat;
use sha2::{Digest, Sha256};

use super::types::DocumentFailure;

const HEX_NIBBLE_BITS: u8 = 4;
const HEX_NIBBLE_MASK: u8 = 0x0f;

pub(super) fn revision(bytes: &[u8]) -> String {
    revision_digest(&Sha256::digest(bytes))
}

pub(super) fn revision_digest(digest: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut revision = String::with_capacity("sha256:".len() + digest.len() * 2);
    revision.push_str("sha256:");
    for &byte in digest {
        revision.push(char::from(HEX[usize::from(byte >> HEX_NIBBLE_BITS)]));
        revision.push(char::from(HEX[usize::from(byte & HEX_NIBBLE_MASK)]));
    }
    revision
}

pub(super) fn file_url(
    path: &Path,
    format: BinaryDocumentFormat,
) -> Result<String, DocumentFailure> {
    url::Url::from_file_path(path)
        .map(|url| url.to_string())
        .map_err(|()| {
            DocumentFailure::intake(
                "canonicalize",
                path,
                Some(format),
                "file path cannot be represented as a URL",
            )
        })
}

include!("source_io_reads.rs");

#[cfg(test)]
#[path = "source_io_tests.rs"]
mod tests;
