use katana_document_viewer::{PersistentCacheError, PersistentDocumentCache};
use parking_lot::RwLock;
use std::sync::{Arc, OnceLock};
use tempfile::TempDir;

const CAPACITY: u64 = 512 * 1024 * 1024;

#[derive(Clone, Debug, Default)]
pub(crate) struct OfficeCache(Arc<RwLock<State>>);

#[derive(Debug, Default)]
struct State {
    closed: bool,
    storage: OnceLock<Option<Storage>>,
}

#[derive(Debug)]
struct Storage {
    cache: PersistentDocumentCache,
    directory: TempDir,
}

impl Storage {
    fn create() -> Result<Self, PersistentCacheError> {
        let mut builder = tempfile::Builder::new();
        builder.prefix("katana-office-");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            const OWNER_ONLY: u32 = 0o700;
            builder.permissions(std::fs::Permissions::from_mode(OWNER_ONLY));
        }
        let directory = builder.tempdir()?;
        let cache = PersistentDocumentCache::new(
            directory.path().to_owned(),
            CAPACITY,
            env!("CARGO_PKG_VERSION").to_owned(),
        )?;
        Ok(Self { cache, directory })
    }

    fn prepare() -> Option<Self> {
        match Self::create() {
            Ok(store) => Some(store),
            Err(error) => {
                tracing::warn!(%error, "Office conversion cache unavailable");
                None
            }
        }
    }

    fn close(self) {
        drop(self.cache);
        if let Err(error) = self.directory.close() {
            tracing::error!(%error, "Could not remove temporary Office conversions");
        }
    }
}

impl OfficeCache {
    pub(super) fn with_cache<T>(
        &self,
        operation: impl FnOnce(Option<PersistentDocumentCache>) -> T,
    ) -> T {
        /* WHY: アプリの終了処理が変換中の保存先を消さないようにする。 */
        let state = self.0.read();
        if state.closed {
            return operation(None);
        }
        let storage = state.storage.get_or_init(Storage::prepare);
        operation(storage.as_ref().map(|store| store.cache.clone()))
    }

    #[cfg(test)]
    pub(crate) fn usage_for_test(&self) -> u64 {
        let guard = self.0.read();
        let storage = guard.storage.get().and_then(Option::as_ref);
        storage.map_or(0, |store| store.cache.used_bytes().expect("cache size"))
    }

    pub(crate) fn shutdown(&self) {
        let mut state = self.0.write();
        state.closed = true;
        if let Some(store) = state.storage.take().flatten() {
            store.close();
        }
    }
}
