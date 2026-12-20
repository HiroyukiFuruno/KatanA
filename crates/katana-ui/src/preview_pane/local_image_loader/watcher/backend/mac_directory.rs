use super::vnode::DirectoryEvents;
use notify::{Config, EventHandler, RecommendedWatcher, RecursiveMode, Watcher, WatcherKind};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub(in crate::preview_pane::local_image_loader::watcher) struct ImageWatcher {
    primary: RecommendedWatcher,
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
            primary,
            directories,
        })
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        self.primary.watch(path, mode)?;
        if let Some(directories) = &mut self.directories
            && let Err(error) = directories.add(path)
        {
            tracing::warn!(%error, ?path, "directory event registration unavailable");
        }
        Ok(())
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        if let Some(directories) = &mut self.directories {
            directories.remove(path);
        }
        self.primary.unwatch(path)
    }

    fn kind() -> WatcherKind {
        RecommendedWatcher::kind()
    }
}
