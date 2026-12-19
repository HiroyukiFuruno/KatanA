use super::*;
use egui::load::{ImageLoader, SizeHint};

#[test]
fn svg_loader_load_unsupported_uri_returns_not_supported() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();
    let result = loader.load(&ctx, "https://example.com/image.png", SizeHint::default());
    assert!(result.is_err());
}

#[test]
fn svg_loader_forget_removes_cached_entry() {
    let loader = KatanaSvgLoader::default();
    loader.cache.lock().push(SvgCacheBucket {
        uri: "test.svg".to_owned(),
        entries: Vec::new(),
    });
    assert!(loader.cache.lock().iter().any(|b| b.uri == "test.svg"));
    loader.forget("test.svg");
    assert!(!loader.cache.lock().iter().any(|b| b.uri == "test.svg"));
}

#[test]
fn svg_loader_forget_all_clears_cache() {
    let loader = KatanaSvgLoader::default();
    loader.cache.lock().push(SvgCacheBucket {
        uri: "a.svg".to_owned(),
        entries: Vec::new(),
    });
    loader.cache.lock().push(SvgCacheBucket {
        uri: "b.svg".to_owned(),
        entries: Vec::new(),
    });
    loader.forget_all();
    assert!(loader.cache.lock().is_empty());
}

#[test]
fn svg_loader_byte_size_empty_cache() {
    let loader = KatanaSvgLoader::default();
    assert_eq!(loader.byte_size(), 0);
}

#[test]
fn svg_loader_byte_size_with_entries() {
    let loader = KatanaSvgLoader::default();
    let image = ColorImage::new([2, 2], vec![egui::Color32::RED; 4]);
    let mut bucket = SvgCacheBucket {
        uri: "test.svg".to_owned(),
        entries: Vec::new(),
    };
    bucket.entries.push(SvgCacheEntry {
        size_hint: SizeHint::default(),
        data: Entry {
            last_used: AtomicU64::new(0),
            result: Ok(Arc::new(image)),
        },
    });
    loader.cache.lock().push(bucket);
    assert_eq!(loader.byte_size(), 4 * size_of::<egui::Color32>());
}

#[test]
fn svg_loader_byte_size_with_error_entry() {
    let loader = KatanaSvgLoader::default();
    let mut bucket = SvgCacheBucket {
        uri: "err.svg".to_owned(),
        entries: Vec::new(),
    };
    bucket.entries.push(SvgCacheEntry {
        size_hint: SizeHint::default(),
        data: Entry {
            last_used: AtomicU64::new(0),
            result: Err("rasterize failed".to_string()),
        },
    });
    loader.cache.lock().push(bucket);
    assert_eq!(loader.byte_size(), "rasterize failed".len());
}

#[test]
fn svg_loader_end_pass_evicts_stale_entries() {
    let loader = KatanaSvgLoader::default();
    loader.cache.lock().push(SvgCacheBucket {
        uri: "test.svg".to_owned(),
        entries: vec![cached_image(1.0, 0), cached_image(2.0, 9)],
    });

    loader.end_pass(10);

    let cache = loader.cache.lock();
    let bucket = cache
        .iter()
        .find(|b| b.uri == "test.svg")
        .expect("uri should still exist");
    assert_eq!(
        bucket.entries.len(),
        1,
        "stale entry should have been evicted"
    );
    assert_eq!(
        bucket.entries[0]
            .data
            .last_used
            .load(std::sync::atomic::Ordering::Relaxed),
        9
    );
}

fn cached_image(scale: f32, last_used: u64) -> SvgCacheEntry {
    SvgCacheEntry {
        size_hint: SizeHint::Scale(scale.into()),
        data: Entry {
            last_used: AtomicU64::new(last_used),
            result: Ok(Arc::new(ColorImage::new([1, 1], vec![egui::Color32::RED]))),
        },
    }
}
