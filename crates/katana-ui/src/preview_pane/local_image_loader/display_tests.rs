use super::*;

const TEST_BACKGROUND: egui::Color32 = crate::theme_bridge::WHITE;
const EXPIRY_FRAME: u64 = 3;

#[test]
fn local_textures_fit_the_active_device_limit_on_both_axes() {
    for size in [[2, 19067], [19067, 2], [32, 32], [31, 1]] {
        let loader = LocalImageLoader::default();
        let context = egui::Context::default();
        context.input_mut(|input| input.max_texture_side = 32);
        let key = RequestKey {
            path: PathBuf::from(format!("device-limit-{size:?}.png")),
            background: TEST_BACKGROUND,
        };
        loader.store_result(
            key.clone(),
            Ok(egui::ColorImage::filled(size, TEST_BACKGROUND)),
        );
        let LocalTextureStatus::Ready(texture) =
            loader.texture(&context, &key.path, key.background, 0)
        else {
            panic!("image must remain displayable")
        };
        assert!(
            texture
                .size()
                .into_iter()
                .all(|side| (1..=32).contains(&side))
        );
        if size.into_iter().all(|side| side <= 32) {
            assert_eq!(texture.size(), size);
        }
    }
}

#[test]
fn small_displayed_textures_survive_reuse_cache_eviction() {
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let displayed = display_small_textures(&loader, &context);
    assert_reused_textures(&loader, &context, &displayed);
    assert_active_textures_expire(&loader, displayed.len());
}

fn display_small_textures(
    loader: &LocalImageLoader,
    context: &egui::Context,
) -> Vec<(RequestKey, egui::TextureId)> {
    let mut displayed = Vec::new();
    for index in 0..=CACHE_ENTRY_LIMIT {
        let key = RequestKey {
            path: PathBuf::from(format!("visible-small-{index}.png")),
            background: TEST_BACKGROUND,
        };
        loader.store_result(
            key.clone(),
            Ok(egui::ColorImage::new([1, 1], vec![TEST_BACKGROUND])),
        );
        let LocalTextureStatus::Ready(texture) =
            loader.texture(context, &key.path, key.background, index)
        else {
            panic!("first display must produce a texture")
        };
        displayed.push((key, texture.id()));
    }
    displayed
}

fn assert_reused_textures(
    loader: &LocalImageLoader,
    context: &egui::Context,
    displayed: &[(RequestKey, egui::TextureId)],
) {
    loader.poll(1);
    for (index, (key, expected)) in displayed.iter().enumerate() {
        let LocalTextureStatus::Ready(texture) =
            loader.texture(context, &key.path, key.background, index)
        else {
            panic!("visible small texture must survive reusable-cache eviction")
        };
        assert_eq!(texture.id(), *expected);
    }
    {
        let cache = loader.inner.cache.lock().expect("cache lock");
        assert!(cache.ready.len() <= CACHE_ENTRY_LIMIT);
        assert!(cache.textures.len() <= CACHE_ENTRY_LIMIT);
        assert!(cache.bytes <= IMAGE_CACHE_LIMIT);
        assert_eq!(cache.active_textures.len(), displayed.len());
    }
}

fn assert_active_textures_expire(loader: &LocalImageLoader, displayed_len: usize) {
    loader.poll(2);
    assert_eq!(
        loader
            .inner
            .cache
            .lock()
            .expect("cache lock")
            .active_textures
            .len(),
        displayed_len
    );
    loader.poll(EXPIRY_FRAME);
    assert!(
        loader
            .inner
            .cache
            .lock()
            .expect("cache lock")
            .active_textures
            .is_empty()
    );
    loader.reset();
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(cache.ready.is_empty());
    assert!(cache.textures.is_empty());
    assert!(cache.active_textures.is_empty());
}
