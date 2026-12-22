use super::super::watcher_tests::{RGBA_CHANNELS, fixture_path, prepared_fixture_path, wait_ready};
use super::super::{LocalImageLoader, LocalImageStatus};
use super::backend::Backend;
use super::registration::Registration;
use super::tests::save_png;
use super::{ImageWatcher, Targets, WatchRequest, unwatch_unused_dirs};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

const TEST_BACKGROUND: eframe::egui::Color32 = crate::theme_bridge::WHITE;
const RED_PIXEL: [u8; RGBA_CHANNELS] = [255, 0, 0, 255];

fn register_and_load(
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

#[test]
fn adding_a_directory_invalidates_existing_subscription_after_backend_restart() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_first, first_path) = prepared_fixture_path(RED_PIXEL);
    let (_second, second_path) = fixture_path();
    save_png(&second_path, RED_PIXEL);
    let first = LocalImageLoader::default();
    let second = LocalImageLoader::default();
    let mut watcher = Backend::create(|_| {}).expect("image watcher");
    let mut directories = HashSet::new();
    let mut targets = Targets::new();
    register_and_load(
        &first,
        &first_path,
        &mut watcher,
        &mut directories,
        &mut targets,
    );
    let revision = first.path_revision(&first_path);
    register_and_load(
        &second,
        &second_path,
        &mut watcher,
        &mut directories,
        &mut targets,
    );
    assert_restarted_subscription(&first, &first_path, revision);
}

#[test]
fn removing_a_directory_invalidates_remaining_subscription_after_backend_restart() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_first, first_path) = prepared_fixture_path(RED_PIXEL);
    let (_second, second_path) = fixture_path();
    save_png(&second_path, RED_PIXEL);
    let first = LocalImageLoader::default();
    let second = LocalImageLoader::default();
    let mut watcher = Backend::create(|_| {}).expect("image watcher");
    let mut directories = HashSet::new();
    let mut targets = Targets::new();

    for (loader, path) in [(&first, &first_path), (&second, &second_path)] {
        register_and_load(loader, path, &mut watcher, &mut directories, &mut targets);
    }
    first.poll(0);
    wait_ready(&first, &first_path, TEST_BACKGROUND, RED_PIXEL);
    let revision = first.path_revision(&first_path);
    let second_parent =
        std::fs::canonicalize(second_path.parent().expect("parent")).expect("canonical parent");
    targets.retain(|_, owners| {
        owners.retain(|target| !target.owner.ptr_eq(&Arc::downgrade(&second.inner)));
        !owners.is_empty()
    });
    unwatch_unused_dirs(&mut watcher, &mut directories, &targets);
    assert_removed_subscription(&first, &first_path, revision, &second_parent, &directories);
}

fn assert_restarted_subscription(loader: &LocalImageLoader, path: &Path, previous: u64) {
    loader.poll(0);
    assert!(loader.path_revision(path) > previous);
    assert!(loader.watch_error(path).is_none());
    assert!(matches!(
        loader.request(path, TEST_BACKGROUND),
        LocalImageStatus::Pending
    ));
    wait_ready(loader, path, TEST_BACKGROUND, RED_PIXEL);
}

fn assert_removed_subscription(
    loader: &LocalImageLoader,
    path: &Path,
    previous: u64,
    removed_parent: &Path,
    directories: &HashSet<std::path::PathBuf>,
) {
    loader.poll(0);
    assert!(!directories.contains(removed_parent));
    assert!(loader.path_revision(path) > previous);
    assert!(loader.watch_error(path).is_none());
    wait_ready(loader, path, TEST_BACKGROUND, RED_PIXEL);
}

#[test]
fn backend_rescan_flag_invalidates_registered_image_without_a_path() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_root, path) = fixture_path();
    save_png(&path, RED_PIXEL);
    let loader = LocalImageLoader::default();
    let mut watcher = Backend::create(|_| {}).expect("image watcher");
    let mut directories = HashSet::new();
    let mut targets = Targets::new();
    register_and_load(&loader, &path, &mut watcher, &mut directories, &mut targets);
    let revision = loader.path_revision(&path);
    super::events::notify_event(
        notify::Event::new(notify::EventKind::Other).set_flag(notify::event::Flag::Rescan),
        &mut targets,
    );
    loader.poll(0);
    assert!(loader.path_revision(&path) > revision);
    assert!(loader.watch_error(&path).is_none());
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
}
