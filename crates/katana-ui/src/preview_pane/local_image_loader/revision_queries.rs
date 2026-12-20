use super::LocalImageLoader;
use std::path::Path;
use std::sync::atomic::Ordering;

impl LocalImageLoader {
    pub(crate) fn path_revision(&self, path: &Path) -> u64 {
        self.inner
            .path_revisions
            .lock()
            .ok()
            .and_then(|revisions| revisions.get(path).copied())
            .unwrap_or(0)
    }

    pub(super) fn generation(&self) -> u64 {
        self.inner.generation.load(Ordering::Acquire)
    }

    pub(super) fn watch_error(&self, path: &Path) -> Option<String> {
        self.inner
            .watch_errors
            .lock()
            .ok()
            .and_then(|errors| errors.get(path).map(|failure| failure.error.clone()))
    }
}
