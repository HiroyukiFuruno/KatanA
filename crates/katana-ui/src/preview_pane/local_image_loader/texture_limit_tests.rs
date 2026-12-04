use super::{Arc, LocalImageLoader, LocalImageStatus, LocalImageTexture, egui};

#[test]
fn oversized_source_does_not_cache_fitted_cpu_or_texture_result() {
    let loader = LocalImageLoader::default();
    let key = super::RequestKey {
        path: std::path::PathBuf::from("oversized-source-fitted"),
        background: crate::theme_bridge::WHITE,
    };
    loader.store_result_with_source_bytes(
        key.clone(),
        Ok(egui::ColorImage::new(
            [2, 2],
            vec![crate::theme_bridge::WHITE; 4],
        )),
        super::IMAGE_CACHE_LIMIT + 1,
    );
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(!cache.ready.contains_key(&key));
    assert!(cache.active_images.contains_key(&key));
    drop(cache);
    let ctx = egui::Context::default();
    let super::LocalTextureStatus::Ready(_) = loader.texture(&ctx, &key.path, key.background, 1)
    else {
        panic!("fitted oversized source should remain displayable");
    };
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(!cache.textures.contains_key(&key));
}

#[test]
fn worker_fits_large_source_before_ready_result() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("large-source.png");
    image::RgbaImage::new(4_096, 4)
        .save(&path)
        .expect("large source PNG");
    let loader = LocalImageLoader::default();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        loader.poll(0);
        match loader.request_with_limit(&path, crate::theme_bridge::WHITE, 1_024) {
            LocalImageStatus::Ready(image) => {
                assert_eq!(image.size(), [1_024, 1]);
                assert_eq!(image.source_size(), egui::vec2(4_096.0, 4.0));
                break;
            }
            LocalImageStatus::Failed(error) => panic!("decode failed: {error}"),
            LocalImageStatus::Pending => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "worker fit remained pending"
                );
                std::thread::yield_now();
            }
        }
    }
}

#[test]
fn repository_png_that_crashed_startup_fits_the_real_device_limit() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/candidates/katana/legacy-krr-0.4.19/export_png/sample.png");
    let cancellation = super::super::cancellable_read::ReadCancellation::new(|| false);
    let image = super::decode::ImageDecodeOps::load_image(
        &path,
        crate::theme_bridge::WHITE,
        &cancellation,
        None,
    )
    .expect("decode the actual reported PNG");
    assert_eq!(image.size(), [1280, 19067]);
    let context = egui::Context::default();
    context.input_mut(|input| input.max_texture_side = 8192);
    let texture = LocalImageTexture::load(&context, "startup-regression".into(), Arc::new(image));
    assert_eq!(texture.size(), [549, 8192]);
    assert_eq!(texture.source_size, egui::vec2(1280.0, 19067.0));
    let mut delta = context.tex_manager().write().take_delta();
    let upload = delta.set.get(&texture.id()).unwrap().last().unwrap();
    assert_eq!(upload.image.size(), [549, 8192]);
    delta.clear();
}

#[test]
fn fitting_preserves_premultiplied_alpha_and_original_source_size() {
    let context = egui::Context::default();
    context.input_mut(|input| input.max_texture_side = 32);
    let sample = egui::ColorImage::from_rgba_unmultiplied([1, 1], &[160, 80, 40, 128]);
    let pixel = sample.pixels()[0];
    let source = Arc::new(egui::ColorImage::filled([2, 64], pixel));
    let texture = LocalImageTexture::load(&context, "alpha-regression".into(), source);
    assert_eq!(texture.size(), [1, 32]);
    assert_eq!(texture.source_size, egui::vec2(2.0, 64.0));
    let mut delta = context.tex_manager().write().take_delta();
    let upload = delta.set.get(&texture.id()).unwrap().last().unwrap();
    let egui::ImageData::Color(image) = &upload.image;
    assert!(image.pixels().iter().all(|actual| *actual == pixel));
    delta.clear();
}
