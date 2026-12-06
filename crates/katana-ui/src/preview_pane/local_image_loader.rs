use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, atomic::AtomicU64, mpsc};

mod cache;
mod constructor;
mod decode;
mod decode_retry;
#[cfg(test)]
mod decode_retry_boundary_tests;
mod overflow;
mod perf;
mod pool;
mod queue;
mod retry;
mod revision;
mod revision_cache;
mod texture;
mod texture_image;
#[cfg(test)]
mod texture_limit_tests;
mod watcher;

pub(crate) use texture_image::LocalImageTexture;

use pool::{GlobalPool, ResultMessage, Work};
use watcher::WatchEvent;

const REQUEST_CAPACITY: usize = 2;
const INVALIDATION_QUEUE_CAPACITY: usize = 256;
const IMAGE_CACHE_LIMIT: usize = 64 * 1024 * 1024;
const CACHE_ENTRY_LIMIT: usize = 16;

type DeferredWatchResults = HashMap<PathBuf, (u64, Result<(), String>)>;

#[derive(Clone, Hash, PartialEq, Eq)]
struct RequestKey {
    path: PathBuf,
    background: egui::Color32,
}

struct Cache {
    ready: HashMap<RequestKey, decode_retry::CachedResult>,
    textures: HashMap<RequestKey, LocalImageTexture>,
    active_images: HashMap<RequestKey, (decode_retry::CachedResult, u64)>,
    active_textures: HashMap<RequestKey, (LocalImageTexture, u64)>,
    bytes: usize,
}

struct Inner {
    result_rx: Mutex<mpsc::Receiver<ResultMessage>>,
    result_tx: mpsc::Sender<ResultMessage>,
    invalidation_rx: Mutex<mpsc::Receiver<WatchEvent>>,
    invalidation_tx: mpsc::SyncSender<WatchEvent>,
    invalidation_overflow: std::sync::atomic::AtomicBool,
    repaint_context: Mutex<Option<egui::Context>>,
    pending: Mutex<HashSet<RequestKey>>,
    path_revisions: Mutex<HashMap<PathBuf, u64>>,
    watched_paths: Mutex<HashSet<PathBuf>>,
    watch_pending: Mutex<HashSet<PathBuf>>,
    watch_errors: Mutex<HashMap<PathBuf, retry::WatchFailure>>,
    deferred_watch_results: Mutex<DeferredWatchResults>,
    cache: Mutex<Cache>,
    generation: AtomicU64,
    active_frame: AtomicU64,
}

#[derive(Clone)]
pub(crate) struct LocalImageLoader {
    inner: Arc<Inner>,
}

pub(crate) enum LocalImageStatus {
    Pending,
    Ready(Arc<egui::ColorImage>),
    Failed(String),
}

pub(crate) enum LocalTextureStatus {
    Pending,
    Ready(LocalImageTexture),
    Failed(String),
}

impl LocalImageLoader {
    pub(crate) fn poll(&self, frame: u64) -> bool {
        self.advance_active_frame(frame);
        let mut changed = self.poll_invalidations();
        let Ok(rx) = self.inner.result_rx.lock() else {
            return false;
        };
        while let Ok(result) = rx.try_recv() {
            crate::preview_pane::image_perf::ImagePerf::emit(
                crate::preview_pane::image_perf::ImagePerf::request(
                    Arc::as_ptr(&self.inner) as usize,
                    result.generation,
                    result.revision,
                ),
                "result_collected",
                &result.key.path,
                format_args!("success={}", result.image.is_ok()),
            );
            if result.generation != self.generation()
                || result.revision != self.path_revision(&result.key.path)
            {
                continue;
            }
            changed = true;
            self.remove_pending(&result.key);
            self.store_result_with_source_bytes(result.key, result.image, result.source_bytes);
        }
        changed
    }

    #[cfg(test)]
    pub(crate) fn request(&self, path: &Path, background: egui::Color32) -> LocalImageStatus {
        self.request_with_limit(path, background, usize::MAX)
    }

    pub(crate) fn request_with_limit(
        &self,
        path: &Path,
        background: egui::Color32,
        max_texture_side: usize,
    ) -> LocalImageStatus {
        let key = RequestKey {
            path: path.to_path_buf(),
            background,
        };
        let watch_failed = self.watch_error(&key.path).is_some();
        if watch_failed {
            self.retry_watch(&key.path);
        }
        if let Some(status) = self.cached_request_status(&key) {
            return status;
        }
        if !watch_failed && let Some(status) = self.ensure_request_watched(&key) {
            return status;
        }
        if self.is_pending(&key) {
            return LocalImageStatus::Pending;
        }
        self.finish_request(key, max_texture_side)
    }

    fn cached_request_status(&self, key: &RequestKey) -> Option<LocalImageStatus> {
        let status = self.cached_status(key)?;
        if matches!(&status, LocalImageStatus::Failed(_)) {
            self.request_decode_repaint(key);
        }
        Some(status)
    }

    fn ensure_request_watched(&self, key: &RequestKey) -> Option<LocalImageStatus> {
        match self.ensure_watched(&key.path) {
            Ok(true) => None,
            Ok(false) => Some(LocalImageStatus::Pending),
            Err(error) => {
                let generation = self.generation();
                self.store_watch_error(key.path.clone(), error, generation);
                self.schedule_watch_retry(key.path.clone(), generation);
                None
            }
        }
    }

    fn finish_request(&self, key: RequestKey, max_texture_side: usize) -> LocalImageStatus {
        let status = self.enqueue_with_limit(key.clone(), max_texture_side);
        if matches!(&status, LocalImageStatus::Failed(_)) {
            self.rearm_decode_failure(&key);
            self.request_decode_repaint(&key);
        }
        status
    }
}

#[cfg(test)]
mod active_display_tests;
#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod cancellation_tests;
#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod failed_decode_retry_tests;
#[cfg(test)]
mod fullscreen_gui_tests;
#[cfg(test)]
mod gui_tests;
#[cfg(test)]
mod healthy_decode_retry_tests;
#[cfg(test)]
mod queue_lifecycle_tests;
#[cfg(test)]
mod queue_pressure_tests;
#[cfg(test)]
mod repaint_tests;
#[cfg(test)]
mod retry_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod watcher_overflow_tests;
#[cfg(test)]
mod watcher_tests;
