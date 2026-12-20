use super::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const TEST_BACKGROUND: egui::Color32 = crate::theme_bridge::WHITE;
pub(super) const WAIT_SECONDS: u64 = 5;
pub(super) const RGBA_CHANNELS: usize = 4;
const RED_PIXEL: [u8; 4] = [255, 0, 0, 255];
const GREEN_PIXEL: [u8; 4] = [0, 255, 0, 255];
const BLUE_PIXEL: [u8; 4] = [0, 0, 255, 255];

pub(super) fn fixture_path() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::Builder::new()
        .prefix("katana-local-image-watch-")
        .tempdir_in(".")
        .expect("fixture directory");
    std::fs::create_dir_all(root.path().join("nested")).expect("nested directory");
    let current = std::env::current_dir().expect("current directory");
    let relative_root = root.path().strip_prefix(current).expect("relative fixture");
    let path = relative_root.join("nested/../image.png");
    (root, path)
}

pub(super) fn prepared_fixture_path(pixel: [u8; RGBA_CHANNELS]) -> (tempfile::TempDir, PathBuf) {
    let (root, path) = fixture_path();
    image::RgbaImage::from_pixel(1, 1, image::Rgba(pixel))
        .save(&path)
        .expect("fixture PNG");
    (root, path)
}

pub(super) fn wait_ready(
    loader: &LocalImageLoader,
    path: &Path,
    background: egui::Color32,
    expected: [u8; RGBA_CHANNELS],
) {
    let deadline = Instant::now() + Duration::from_secs(WAIT_SECONDS);
    let mut frame = 0;
    while Instant::now() < deadline {
        loader.poll(frame);
        if let LocalImageStatus::Ready(image) = loader.request(path, background)
            && image.pixels().first().map(egui::Color32::to_array) == Some(expected)
        {
            return;
        }
        frame += 1;
        std::thread::yield_now();
    }
    let state = super::watcher_overflow_tests::watch_state(loader, path);
    panic!("watcher did not publish expected image: {expected:?}; {state}");
}

fn wait_revision(loader: &LocalImageLoader, path: &Path, previous: u64) {
    let deadline = Instant::now() + Duration::from_secs(WAIT_SECONDS);
    let mut frame = 0;
    while Instant::now() < deadline {
        loader.poll(frame);
        if loader.path_revision(path) != previous {
            return;
        }
        frame += 1;
        std::thread::yield_now();
    }
    let state = super::watcher_overflow_tests::watch_state(loader, path);
    panic!("watcher did not publish revision: {state}");
}

#[test]
fn atomic_replace_reloads_relative_path_without_touching_other_background() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (root, path) = prepared_fixture_path(RED_PIXEL);
    let other_path = root.path().join("other.png");
    let sentinel_path = root.path().join("sentinel.png");
    save_png(&other_path, BLUE_PIXEL);
    save_png(&sentinel_path, RED_PIXEL);
    let loader = LocalImageLoader::default();
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    wait_ready(&loader, &path, crate::theme_bridge::BLACK, RED_PIXEL);
    wait_ready(&loader, &other_path, TEST_BACKGROUND, BLUE_PIXEL);
    wait_ready(&loader, &sentinel_path, TEST_BACKGROUND, RED_PIXEL);
    #[cfg(target_os = "macos")]
    synchronize_fixture(&loader, &root.path().join("ready.png"));
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    wait_ready(&loader, &path, crate::theme_bridge::BLACK, RED_PIXEL);
    wait_ready(&loader, &other_path, TEST_BACKGROUND, BLUE_PIXEL);
    let LocalImageStatus::Ready(other_image) = loader.request(&other_path, TEST_BACKGROUND) else {
        panic!("unrelated image must be cached");
    };
    assert_sentinel_is_unrelated(&loader, &path, &sentinel_path);

    let replacement = root.path().join("replacement.png");
    save_png(&replacement, GREEN_PIXEL);
    std::fs::rename(&replacement, root.path().join("image.png")).expect("atomic replacement");
    wait_ready(&loader, &path, TEST_BACKGROUND, GREEN_PIXEL);
    wait_ready(&loader, &path, crate::theme_bridge::BLACK, GREEN_PIXEL);
    assert_same_cached_image(&loader, &other_path, other_image);
}

fn assert_sentinel_is_unrelated(loader: &LocalImageLoader, path: &Path, sentinel_path: &Path) {
    let revision = loader.path_revision(path);
    let sentinel_revision = loader.path_revision(sentinel_path);
    let _ = std::fs::read(path).expect("access event source");
    const CYAN_PIXEL: [u8; 4] = [0, 255, 255, 255];
    save_png(sentinel_path, CYAN_PIXEL);
    wait_revision(loader, sentinel_path, sentinel_revision);
    wait_ready(loader, sentinel_path, TEST_BACKGROUND, CYAN_PIXEL);
    assert_eq!(loader.path_revision(path), revision);
}

fn assert_same_cached_image(
    loader: &LocalImageLoader,
    path: &Path,
    initial: Arc<egui::ColorImage>,
) {
    let LocalImageStatus::Ready(current) = loader.request(path, TEST_BACKGROUND) else {
        panic!("unrelated image must remain cached");
    };
    assert!(Arc::ptr_eq(&current, &initial));
}

#[test]
fn reset_drops_old_watch_generation_before_rerequest() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_root, path) = fixture_path();
    save_png(&path, RED_PIXEL);
    let loader = LocalImageLoader::default();
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    loader
        .inner
        .deferred_watch_results
        .lock()
        .expect("deferred errors lock")
        .insert(
            path.clone(),
            (loader.generation(), Err("stale failure".to_owned())),
        );
    loader.reset();
    assert!(
        loader
            .inner
            .deferred_watch_results
            .lock()
            .expect("deferred errors lock")
            .is_empty()
    );
    save_png(&path, GREEN_PIXEL);
    wait_ready(&loader, &path, TEST_BACKGROUND, GREEN_PIXEL);
}

#[path = "registration_tests.rs"]
mod registration_tests;
fn save_png(path: &Path, pixel: [u8; RGBA_CHANNELS]) {
    image::RgbaImage::from_pixel(1, 1, image::Rgba(pixel))
        .save(path)
        .expect("fixture PNG");
}

/* WHY: 初期作成通知が遅れても、未作成のマーカーへの通知とは区別できる。 */
#[cfg(target_os = "macos")]
fn synchronize_fixture(loader: &LocalImageLoader, marker: &Path) {
    super::tests::wait_for_registration(loader, marker);
    let revision = loader.path_revision(marker);
    save_png(marker, BLUE_PIXEL);
    wait_revision(loader, marker, revision);
    wait_ready(loader, marker, TEST_BACKGROUND, BLUE_PIXEL);
}
