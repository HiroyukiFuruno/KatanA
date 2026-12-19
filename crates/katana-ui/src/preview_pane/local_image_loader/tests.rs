use super::*;
use std::time::Duration;

impl LocalImageLoader {
    pub(super) fn store_result(&self, key: RequestKey, image: Result<egui::ColorImage, String>) {
        let source_bytes = image
            .as_ref()
            .map_or(0, |image| std::mem::size_of_val(image.pixels()));
        self.store_result_with_source_bytes(key, image, source_bytes);
    }
}

pub(super) const TEST_BACKGROUND: egui::Color32 = crate::theme_bridge::WHITE;
pub(super) const LARGE_IMAGE_SIZE: [usize; 2] = [6000, 4000];

fn test_png_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "katana-local-image-{name}-{}-{}.png",
        std::process::id(),
        name.len()
    ))
}

fn wait_for(loader: &LocalImageLoader, path: &Path) -> LocalImageStatus {
    for frame in 0..100 {
        loader.poll(frame);
        let status = loader.request(path, TEST_BACKGROUND);
        if !matches!(status, LocalImageStatus::Pending) {
            return status;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    LocalImageStatus::Pending
}

pub(super) fn active_texture_count(loader: &LocalImageLoader) -> usize {
    loader
        .inner
        .cache
        .lock()
        .expect("cache lock")
        .active_textures
        .len()
}

pub(super) fn active_texture_exists(loader: &LocalImageLoader, key: &RequestKey) -> bool {
    loader
        .inner
        .cache
        .lock()
        .expect("cache lock")
        .active_textures
        .contains_key(key)
}

/* WHY: デコードの待ち時間に、前のテストの監視解除やOS側の登録待ちを含めない。 */
fn decoder_with_watch(path: &Path) -> LocalImageLoader {
    let loader = LocalImageLoader::default();
    wait_for_registration(&loader, path);
    loader
}

pub(super) fn wait_for_registration(loader: &LocalImageLoader, path: &Path) {
    let deadline =
        std::time::Instant::now() + Duration::from_secs(super::watcher_tests::WAIT_SECONDS);
    while std::time::Instant::now() < deadline {
        loader.poll(0);
        if loader.ensure_watched(path).expect("register image watcher") {
            return;
        }
        std::thread::yield_now();
    }
    panic!(
        "watch registration timed out: {}",
        super::watcher_overflow_tests::watch_state(loader, path)
    );
}

#[test]
fn local_png_is_decoded_off_request_and_composited() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let path = test_png_path("decode");
    let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 128]));
    image.save(&path).expect("test PNG should be written");
    let loader = decoder_with_watch(&path);
    assert!(matches!(
        loader.request(&path, TEST_BACKGROUND),
        LocalImageStatus::Pending
    ));
    let status = wait_for(&loader, &path);
    let LocalImageStatus::Ready(image) = status else {
        match status {
            LocalImageStatus::Failed(error) => panic!("PNG decode failed: {error}"),
            LocalImageStatus::Pending => panic!(
                "PNG decode remained pending: {}",
                super::watcher_overflow_tests::watch_state(&loader, &path)
            ),
            LocalImageStatus::Ready(_) => unreachable!(),
        }
    };
    assert_eq!(image.size(), [1, 1]);
    assert_ne!(
        image.pixels()[0],
        egui::Color32::from_rgba_unmultiplied(255, 0, 0, 128)
    );
    let _ = std::fs::remove_file(path);
}
#[test]
fn sixteen_bit_rgba_png_is_decoded_without_loss_of_dimensions() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let path = test_png_path("rgba16");
    let image: image::ImageBuffer<image::Rgba<u16>, Vec<u16>> =
        image::ImageBuffer::from_pixel(2, 1, image::Rgba([u16::MAX, 32_768, 16_384, u16::MAX]));
    image.save(&path).expect("16-bit PNG should be written");
    let loader = decoder_with_watch(&path);
    let status = wait_for(&loader, &path);
    let LocalImageStatus::Ready(image) = status else {
        panic!(
            "16-bit PNG should load: {}",
            super::watcher_overflow_tests::watch_state(&loader, &path)
        )
    };
    assert_eq!(image.size(), [2, 1]);
    assert_eq!(image.pixels()[0].to_array(), [255, 128, 64, 255]);
    let _ = std::fs::remove_file(path);
}
#[test]
fn failed_result_is_cached_without_retrying() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let path = test_png_path("missing");
    let loader = LocalImageLoader::default();
    #[cfg(target_os = "macos")]
    wait_for_registration(&loader, &path);
    let status = wait_for(&loader, &path);
    assert!(matches!(status, LocalImageStatus::Failed(_)));
    assert!(matches!(
        loader.request(&path, TEST_BACKGROUND),
        LocalImageStatus::Failed(_)
    ));
}

#[test]
fn reset_discards_old_generation_result() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let path = test_png_path("generation");
    let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 0, 255, 255]));
    image.save(&path).expect("test PNG should be written");
    let loader = LocalImageLoader::default();
    assert!(matches!(
        loader.request(&path, TEST_BACKGROUND),
        LocalImageStatus::Pending
    ));
    loader.reset();
    for frame in 0..20 {
        loader.poll(frame);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(matches!(
        loader.request(&path, TEST_BACKGROUND),
        LocalImageStatus::Pending
    ));
    let _ = std::fs::remove_file(path);
}
