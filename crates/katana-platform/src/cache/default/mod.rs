use crate::cache::{CacheFacade, LockOps, PersistentKey};
use parking_lot::RwLock;
use std::path::PathBuf;

/* WHY: Extracted from monolithic cache module to provide file-based persistent cache functionality.
SAFETY: Implements thread-safe locking mechanisms via RwLock and gracefully handles OS cache paths. */

mod migration;
mod types;

pub use types::{DefaultCacheService, PlatformCachePathResolver};

impl DefaultCacheService {
    /* WHY: Creates a new `DefaultCacheService` with the specified persistent root path. */
    pub fn new(persistent_path: PathBuf) -> Self {
        let kv_dir = if let Some(parent) = persistent_path.parent() {
            if parent.as_os_str().is_empty() {
                PathBuf::from("kv")
            } else {
                parent.join("kv")
            }
        } else {
            PathBuf::from("kv")
        };

        let persistent_map = Self::init_and_migrate(&persistent_path, &kv_dir);

        Self {
            memory: RwLock::new(Vec::new()),
            persistent_base_path: kv_dir,
            persistent: RwLock::new(persistent_map),
        }
    }

    pub fn with_default_path() -> Self {
        Self::new(PlatformCachePathResolver::cache_json_path())
    }

    /* WHY: Clears all subdirectories in the Katana cache directory (e.g., http-image-cache, plantuml, tmp)
    while preserving files in the root like `cache.json`. */
    pub fn clear_all_directories() {
        let base = PlatformCachePathResolver::cache_root();
        Self::clear_all_directories_in(&base);
        Self::clear_temporary_diagram_images();
    }

    fn clear_directory(path: &std::path::Path) {
        let Ok(sub_entries) = std::fs::read_dir(path) else {
            let _ = std::fs::remove_dir_all(path);
            return;
        };

        for sub_entry in sub_entries.flatten() {
            let _ = std::fs::remove_file(sub_entry.path());
        }
        let _ = std::fs::remove_dir_all(path);
    }

    pub fn clear_all_directories_in(base: &std::path::Path) {
        let Ok(entries) = std::fs::read_dir(base) else {
            return;
        };

        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_dir() {
                Self::clear_directory(&entry.path());
            }
        }
    }
}

impl Default for DefaultCacheService {
    fn default() -> Self {
        Self::with_default_path()
    }
}

impl CacheFacade for DefaultCacheService {
    fn get_memory(&self, key: &str) -> Option<String> {
        let map = LockOps::read_guard(&self.memory);
        map.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    fn set_memory(&self, key: &str, value: String) {
        let mut map = LockOps::write_guard(&self.memory);
        if let Some(pos) = map.iter().position(|(k, _)| k == key) {
            if let Some(entry) = map.get_mut(pos) {
                entry.1 = value;
            }
        } else {
            map.push((key.to_string(), value));
        }
    }

    fn get_persistent(&self, key: &str) -> Option<String> {
        let map = LockOps::read_guard(&self.persistent);
        map.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    fn set_persistent(&self, key: &str, value: String) -> anyhow::Result<()> {
        let p_key = match PersistentKey::from_raw_key(key) {
            Some(pk) => pk,
            None => PersistentKey::Unknown,
        };
        /* WHY: Unknown keys are persisted with a fallback filename rather than dropped,
        preserving forward-compatibility when new key types are introduced. */
        migration::write_persistent_entry(&self.persistent_base_path, key, p_key, &value)?;

        {
            let mut map = LockOps::write_guard(&self.persistent);
            if let Some(entry) = map.iter_mut().find(|(k, _)| k == key) {
                entry.1 = value;
            } else {
                map.push((key.to_string(), value));
            }
        }

        Ok(())
    }

    fn clear_diagram_cache(&self) {
        let Ok(entries) = std::fs::read_dir(&self.persistent_base_path) else {
            let _ = std::fs::remove_dir_all(self.diagram_cache_root_for_service());
            return;
        };

        for entry in entries.flatten() {
            let Ok(file_name) = entry.file_name().into_string() else {
                continue;
            };
            if file_name.starts_with("diagram_") && file_name.ends_with(".json") {
                let _ = std::fs::remove_file(entry.path());
            }
        }

        /* WHY: In-memory map must stay in sync with the on-disk KV to avoid stale reads after clear. */
        let mut map = LockOps::write_guard(&self.persistent);
        map.retain(|(k, _)| !Self::is_diagram_cache_raw_key(k));
        let _ = std::fs::remove_dir_all(self.diagram_cache_root_for_service());
        Self::clear_temporary_diagram_images();
    }

    fn diagram_cache_root(&self) -> Option<PathBuf> {
        Some(self.diagram_cache_root_for_service())
    }
}

impl DefaultCacheService {
    fn is_diagram_cache_raw_key(key: &str) -> bool {
        key.starts_with("diagram:") || key.starts_with("diagram_render:")
    }

    fn clear_temporary_diagram_images() {
        let temp_dir = std::env::temp_dir();
        let cache_dirs = [
            temp_dir.join("katana_mermaid_cache"),
            temp_dir.join("katana_drawio_cache"),
        ];
        for cache_dir in cache_dirs {
            let _ = std::fs::remove_dir_all(cache_dir);
        }
    }

    fn cache_root_for_service(&self) -> PathBuf {
        self.persistent_base_path.parent().map_or_else(
            PlatformCachePathResolver::cache_root,
            std::path::Path::to_path_buf,
        )
    }

    fn diagram_cache_root_for_service(&self) -> PathBuf {
        self.cache_root_for_service()
            .join(".cache")
            .join("diagrams")
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    mod cache_tests;
    mod diagram_tests;
    mod migration_tests;
}
