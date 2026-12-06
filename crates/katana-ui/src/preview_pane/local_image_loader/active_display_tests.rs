use super::tests::{
    LARGE_IMAGE_SIZE, TEST_BACKGROUND, active_texture_count, active_texture_exists,
};
use super::*;

const LAST_ACTIVE_FRAME: u64 = 5;
const PRUNE_FRAME: u64 = 6;

#[test]
fn oversized_images_are_active_but_not_cached() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let loader = LocalImageLoader::default();
    let key = store_oversized_image(&loader);
    let ctx = egui::Context::default();
    ctx.input_mut(|input| input.max_texture_side = 8192);
    let texture = assert_oversized_texture_is_reused(&loader, &ctx, &key);
    let small_key = store_small_image(&loader);
    assert_cache_transition(&loader, &key, &small_key);
    assert_pruned_after_grace_frame(&loader, &key);
    assert_eq!(texture.size(), LARGE_IMAGE_SIZE);
}

fn store_oversized_image(loader: &LocalImageLoader) -> RequestKey {
    let key = RequestKey {
        path: PathBuf::from("oversized"),
        background: TEST_BACKGROUND,
    };
    loader.store_result(
        key.clone(),
        Ok(egui::ColorImage::new(
            LARGE_IMAGE_SIZE,
            vec![TEST_BACKGROUND; LARGE_IMAGE_SIZE[0] * LARGE_IMAGE_SIZE[1]],
        )),
    );
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(!cache.ready.contains_key(&key));
    assert!(cache.active_images.contains_key(&key));
    key
}

fn assert_oversized_texture_is_reused(
    loader: &LocalImageLoader,
    ctx: &egui::Context,
    key: &RequestKey,
) -> LocalImageTexture {
    let LocalTextureStatus::Ready(texture) = loader.texture(ctx, &key.path, key.background, 1)
    else {
        panic!("oversized image should remain displayable")
    };
    assert_eq!(texture.size(), LARGE_IMAGE_SIZE);
    for frame in 1..LAST_ACTIVE_FRAME {
        loader.poll(frame);
        loader.poll(frame);
        let LocalTextureStatus::Ready(current) = loader.texture(ctx, &key.path, key.background, 1)
        else {
            panic!("displayed texture must not be decoded again")
        };
        assert_eq!(current.id(), texture.id());
    }
    texture
}

fn store_small_image(loader: &LocalImageLoader) -> RequestKey {
    let key = RequestKey {
        path: PathBuf::from("small"),
        background: TEST_BACKGROUND,
    };
    loader.store_result(
        key.clone(),
        Ok(egui::ColorImage::new([1, 1], vec![TEST_BACKGROUND])),
    );
    key
}

fn assert_cache_transition(loader: &LocalImageLoader, key: &RequestKey, small_key: &RequestKey) {
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(!cache.active_images.contains_key(key));
    assert!(cache.active_textures.contains_key(key));
    assert!(cache.ready.contains_key(small_key));
    assert!(cache.bytes <= IMAGE_CACHE_LIMIT);
}

fn assert_pruned_after_grace_frame(loader: &LocalImageLoader, key: &RequestKey) {
    loader.poll(LAST_ACTIVE_FRAME);
    assert!(active_texture_exists(loader, key));
    loader.poll(PRUNE_FRAME);
    assert!(!active_texture_exists(loader, key));
}

#[test]
fn active_display_entries_keep_same_frame_ownership_and_prune_afterward() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let loader = LocalImageLoader::default();
    let ctx = egui::Context::default();
    let textures = seed_active_textures(&loader, &ctx);
    assert_active_textures_are_owned(&loader, &ctx, &textures, 1);
    loader.poll(1);
    assert_active_texture_count(&loader, CACHE_ENTRY_LIMIT + 1);
    let (next_key, next_texture) = add_next_active_texture(&loader, &ctx);
    assert_active_textures_are_owned(&loader, &ctx, &textures, 1);
    assert_texture_is_ready(&loader, &ctx, &next_key, &next_texture);
    loader.poll(2);
    assert_active_texture_count(&loader, CACHE_ENTRY_LIMIT + 2);
    loader.poll(3);
    assert_active_texture_count(&loader, 0);
    loader.reset();
    assert_all_active_entries_are_reset(&loader);
}

fn seed_active_textures(
    loader: &LocalImageLoader,
    ctx: &egui::Context,
) -> Vec<(RequestKey, egui::TextureHandle)> {
    let mut textures = Vec::new();
    for index in 0..=CACHE_ENTRY_LIMIT {
        let key = RequestKey {
            path: PathBuf::from(format!("active-{index}")),
            background: TEST_BACKGROUND,
        };
        let texture = ctx.load_texture(
            format!("active-{index}"),
            egui::ColorImage::new([1, 1], vec![TEST_BACKGROUND]),
            egui::TextureOptions::LINEAR,
        );
        textures.push((key.clone(), texture.clone()));
        loader.store_active_texture(
            key,
            LocalImageTexture {
                source_size: texture.size_vec2(),
                handle: texture,
            },
        );
    }
    assert_active_texture_count(loader, CACHE_ENTRY_LIMIT + 1);
    textures
}

fn assert_active_textures_are_owned(
    loader: &LocalImageLoader,
    ctx: &egui::Context,
    textures: &[(RequestKey, egui::TextureHandle)],
    texture_id: usize,
) {
    for (key, expected) in textures {
        let LocalTextureStatus::Ready(actual) =
            loader.texture(ctx, &key.path, key.background, texture_id)
        else {
            panic!("active texture must remain available")
        };
        assert_eq!(actual.id(), expected.id());
    }
}

fn add_next_active_texture(
    loader: &LocalImageLoader,
    ctx: &egui::Context,
) -> (RequestKey, egui::TextureHandle) {
    let key = RequestKey {
        path: PathBuf::from("active-next"),
        background: TEST_BACKGROUND,
    };
    let texture = ctx.load_texture(
        "active-next",
        egui::ColorImage::new([1, 1], vec![TEST_BACKGROUND]),
        egui::TextureOptions::LINEAR,
    );
    loader.store_active_texture(
        key.clone(),
        LocalImageTexture {
            source_size: texture.size_vec2(),
            handle: texture.clone(),
        },
    );
    (key, texture)
}

fn assert_texture_is_ready(
    loader: &LocalImageLoader,
    ctx: &egui::Context,
    key: &RequestKey,
    expected: &egui::TextureHandle,
) {
    let LocalTextureStatus::Ready(actual) = loader.texture(ctx, &key.path, key.background, 1)
    else {
        panic!("new active texture must remain available")
    };
    assert_eq!(actual.id(), expected.id());
}

fn assert_active_texture_count(loader: &LocalImageLoader, expected: usize) {
    assert_eq!(active_texture_count(loader), expected);
}

fn assert_all_active_entries_are_reset(loader: &LocalImageLoader) {
    let cache = loader.inner.cache.lock().expect("cache lock");
    assert!(cache.active_images.is_empty());
    assert!(cache.active_textures.is_empty());
}
