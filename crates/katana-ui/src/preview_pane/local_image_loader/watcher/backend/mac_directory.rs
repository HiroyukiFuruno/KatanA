use super::super::mac_changes::ImageChanges;
use super::file_stream::FileStream;
use super::vnode::DirectoryEvents;
use notify::{Config, EventHandler, RecommendedWatcher, RecursiveMode, Watcher, WatcherKind};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub(in crate::preview_pane::local_image_loader::watcher) struct ImageWatcher {
    files: FileStream,
    pub(in crate::preview_pane::local_image_loader::watcher) changes: Option<ImageChanges>,
    directories: Option<DirectoryEvents>,
}

impl Watcher for ImageWatcher {
    fn new<F: EventHandler>(handler: F, config: Config) -> notify::Result<Self> {
        let shared = Arc::new(Mutex::new(handler));
        let files = Arc::clone(&shared);
        let primary = RecommendedWatcher::new(
            move |event| {
                files
                    .lock()
                    .expect("file event handler")
                    .handle_event(event)
            },
            config,
        )?;
        /* WHY: 補助キューを確保できない環境でも、既存の画像監視は維持する。 */
        let directories = DirectoryEvents::new(move |event| {
            shared
                .lock()
                .expect("directory event handler")
                .handle_event(event);
        })
        .inspect_err(|error| tracing::warn!(%error, "directory event queue unavailable"))
        .ok();
        Ok(Self {
            files: FileStream::new(primary)?,
            changes: None,
            directories,
        })
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        let tracked = self.directories.as_mut().is_some_and(|directories| {
            directories.add(path)
                .inspect_err(|error| tracing::warn!(%error, ?path, "directory event registration unavailable"))
                .is_ok()
        });
        /* WHY: 変更検査とディレクトリ監視が先に成立した場合に限り、初回表示から
        FSEvents の開始待ちを外す。単独で使う監視器は登録結果をその場で返す。 */
        let deferred = self.changes.is_some() && tracked && mode == RecursiveMode::NonRecursive;
        self.files
            .change(path, Some(mode), deferred)
            .inspect_err(|_| {
                if let Some(directories) = &mut self.directories {
                    directories.remove(path);
                }
            })
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        if let Some(directories) = &mut self.directories {
            directories.remove(path);
        }
        self.files.change(path, None, self.changes.is_some())
    }

    fn kind() -> WatcherKind {
        RecommendedWatcher::kind()
    }
}

#[cfg(test)]
#[path = "mac_directory_tests.rs"]
mod tests;
