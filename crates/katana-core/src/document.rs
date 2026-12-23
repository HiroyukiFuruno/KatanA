use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub path: PathBuf,
    pub buffer: String,
    pub is_dirty: bool,
    pub is_loaded: bool,
    pub is_pinned: bool,
    pub is_reference: bool,
    pub revision: u64,
    pub saved_revision: u64,
    pub last_imported_disk_hash: Option<u64>,
    pub pending_dirty_warning_hash: Option<u64>,
}

const FNV1A_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV1A_PRIME: u64 = 0x100000001b3;

pub struct DocumentOps;

impl DocumentOps {
    pub fn compute_hash(s: &str) -> u64 {
        let mut h: u64 = FNV1A_OFFSET_BASIS;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(FNV1A_PRIME);
        }
        h
    }
}

impl Document {
    pub fn new(path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        let content = content.into();
        let hash = DocumentOps::compute_hash(&content);
        Self {
            path: path.into(),
            buffer: content,
            is_dirty: false,
            is_loaded: true,
            is_pinned: false,
            is_reference: false,
            revision: 0,
            saved_revision: 0,
            last_imported_disk_hash: Some(hash),
            pending_dirty_warning_hash: None,
        }
    }

    pub fn new_empty(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            buffer: String::new(),
            is_dirty: false,
            is_loaded: false,
            is_pinned: false,
            is_reference: false,
            revision: 0,
            saved_revision: 0,
            last_imported_disk_hash: None,
            pending_dirty_warning_hash: None,
        }
    }

    pub fn update_buffer(&mut self, content: impl Into<String>) {
        let new = content.into();
        if self.buffer != new {
            self.buffer = new;
            self.is_dirty = true;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn mark_clean(&mut self) {
        self.is_dirty = false;
        self.saved_revision = self.revision;
        self.last_imported_disk_hash = Some(DocumentOps::compute_hash(&self.buffer));
        self.pending_dirty_warning_hash = None;
    }

    pub fn replace_from_disk(&mut self, content: String) -> bool {
        if self.buffer == content {
            return false;
        }
        self.buffer = content;
        self.revision = self.revision.wrapping_add(1);
        self.mark_clean();
        true
    }

    pub fn file_name(&self) -> Option<&str> {
        self.path.file_name()?.to_str()
    }
}

#[derive(Debug, Error)]
pub enum DocumentError {
    #[error("Failed to read document at {path}: {source}")]
    ReadFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to save document to {path}: {source}")]
    SaveFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl DocumentError {
    pub fn read_failed(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::ReadFailed {
            path: path.into(),
            source,
        }
    }

    pub fn save_failed(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::SaveFailed {
            path: path.into(),
            source,
        }
    }
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
