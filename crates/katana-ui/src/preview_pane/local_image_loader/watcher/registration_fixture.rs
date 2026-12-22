use super::super::LocalImageLoader;
use super::super::watcher_tests::{RGBA_CHANNELS, wait_ready};
use super::{Backend, ImageWatcher, Registration, Targets, WatchRequest};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

const TEST_BACKGROUND: eframe::egui::Color32 = crate::theme_bridge::WHITE;
const RED_PIXEL: [u8; RGBA_CHANNELS] = [255, 0, 0, 255];

pub(super) fn register_fixture(loader: &LocalImageLoader, path: &Path) -> ImageWatcher {
    /* WHY: 先行テストの監視解除と、キューに投入した登録結果の順序を切り離す。 */
    let mut watcher = Backend::create(|_| {}).expect("image watcher");
    register_and_load(
        loader,
        path,
        &mut watcher,
        &mut HashSet::new(),
        &mut Targets::new(),
    );
    watcher
}

pub(super) fn register_and_load(
    loader: &LocalImageLoader,
    path: &Path,
    watcher: &mut ImageWatcher,
    directories: &mut HashSet<std::path::PathBuf>,
    targets: &mut Targets,
) {
    Registration::register(
        WatchRequest {
            owner: Arc::downgrade(&loader.inner),
            path: path.to_path_buf(),
            generation: loader.generation(),
        },
        watcher,
        directories,
        targets,
    );
    loader.poll(0);
    /* WHY: 初回読み込みで共有ワーカーにも登録されるのを防ぐ。 */
    assert!(
        loader
            .inner
            .watched_paths
            .lock()
            .expect("watched paths")
            .contains(path)
    );
    wait_ready(loader, path, TEST_BACKGROUND, RED_PIXEL);
}
