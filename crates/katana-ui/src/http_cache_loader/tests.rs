#![cfg(test)]
#![allow(clippy::module_inception)]
#[cfg(test)]
mod tests {
    use crate::http_cache_loader::disk::{
        CACHE_BODY_EXTENSION, CACHE_META_EXTENSION, HttpCacheDiskOps,
    };
    use crate::http_cache_loader::fetch::HttpCacheFetchOps;
    use crate::http_cache_loader::loader::PersistentHttpLoader;
    use crate::http_cache_loader::types::{CachedFile, HttpCacheEntry};
    use egui::Context;
    use egui::load::{BytesLoader, BytesPoll};
    use std::sync::Arc;
    use std::task::Poll;
    use tempfile::TempDir;

    fn sample_file() -> CachedFile {
        CachedFile {
            bytes: Arc::<[u8]>::from(&b"cached-image"[..]),
            mime: Some("image/svg+xml".to_string()),
        }
    }

    include!("http_cache_disk_roundtrip_tests.rs");
    include!("http_cache_loader_contract_tests.rs");
    include!("http_cache_loader_poll_tests.rs");
    include!("http_cache_disk_contract_tests.rs");
    include!("http_cache_loader_fetch_tests.rs");
    include!("http_cache_disk_cleanup_tests.rs");
}
