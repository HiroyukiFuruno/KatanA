use super::*;

#[test]
fn cached_regular_viewer_texture_drives_watch_retry_without_replacement() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("image.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .save(&path)
        .expect("initial PNG");
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let mut state = ViewerState::default();
    let deadline = Instant::now() + Duration::from_secs(5);
    while state.texture.is_none() && Instant::now() < deadline {
        loader.poll(0);
        show_image(&context, &loader, &path, &mut state);
        std::thread::yield_now();
    }
    let initial = state.texture.as_ref().expect("initial texture").id();
    seed_due_watch_failure(&loader, &path);
    assert_eq!(retry_attempts(&loader, &path), 0);
    show_image(&context, &loader, &path, &mut state);
    assert_eq!(retry_attempts(&loader, &path), 1);
    assert_eq!(
        state.texture.as_ref().expect("cached texture").id(),
        initial
    );
}

#[test]
fn cached_fullscreen_viewer_texture_drives_watch_retry_without_replacement() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("image.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .save(&path)
        .expect("initial PNG");
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let mut state = ViewerState::default();
    let deadline = Instant::now() + Duration::from_secs(5);
    while state.texture.is_none() && Instant::now() < deadline {
        loader.poll(0);
        show_fullscreen_image(&context, &loader, &path, &mut state);
        std::thread::yield_now();
    }
    let initial = state.texture.clone().expect("initial texture");
    seed_due_watch_failure(&loader, &path);
    assert_eq!(retry_attempts(&loader, &path), 0);
    show_fullscreen_image(&context, &loader, &path, &mut state);
    assert_eq!(retry_attempts(&loader, &path), 1);
    assert_eq!(
        state.texture.as_ref().expect("cached texture").id(),
        initial.id()
    );
}

#[test]
fn cached_loader_texture_drives_watch_retry_without_replacement() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("image.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .save(&path)
        .expect("initial PNG");
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let initial = wait_ready_texture(&loader, &context, &path);
    seed_due_watch_failure(&loader, &path);
    assert_eq!(retry_attempts(&loader, &path), 0);
    let LocalTextureStatus::Ready(current) =
        loader.texture(&context, &path, crate::theme_bridge::WHITE, 0)
    else {
        panic!("cached texture must remain ready");
    };
    assert_eq!(retry_attempts(&loader, &path), 1);
    assert_eq!(current.id(), initial.id());
}

#[test]
fn active_loader_texture_drives_watch_retry_without_replacement() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("image.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .save(&path)
        .expect("initial PNG");
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let initial = wait_ready_texture(&loader, &context, &path);
    let key = RequestKey {
        path: path.clone(),
        background: crate::theme_bridge::WHITE,
    };
    remove_reusable_texture(&loader, &key, initial.id());
    seed_due_watch_failure(&loader, &path);
    assert_eq!(retry_attempts(&loader, &path), 0);
    let LocalTextureStatus::Ready(current) =
        loader.texture(&context, &path, crate::theme_bridge::WHITE, 0)
    else {
        panic!("active texture must remain ready");
    };
    assert_eq!(retry_attempts(&loader, &path), 1);
    assert_eq!(current.id(), initial.id());
}

fn remove_reusable_texture(loader: &LocalImageLoader, key: &RequestKey, expected: egui::TextureId) {
    loader
        .inner
        .cache
        .lock()
        .expect("cache lock")
        .textures
        .remove(key);
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(!cache.textures.contains_key(key));
    assert_eq!(
        cache
            .active_textures
            .get(key)
            .map(|(texture, _)| texture.id()),
        Some(expected)
    );
}
