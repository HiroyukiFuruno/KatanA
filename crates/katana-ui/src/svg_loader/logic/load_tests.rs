use super::*;
use egui::load::{ImageLoader, ImagePoll, SizeHint};

#[test]
fn svg_loader_load_data_uri_rasterizes_and_caches() {
    let ctx = Context::default();
    KatanaSvgLoader::install(&ctx);

    let svg_bytes: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="100" height="50" fill="red"/></svg>"#;
    let uri = "bytes://test_red_rect.svg";
    ctx.include_bytes(uri, svg_bytes);

    let loader = KatanaSvgLoader::default();

    let result = loader
        .load(&ctx, uri, SizeHint::default())
        .expect("svg should load from included bytes");
    match result {
        ImagePoll::Ready { image } => {
            assert!(image.size()[0] > 0);
            assert!(image.size()[1] > 0);
        }
        ImagePoll::Pending { .. } => panic!("expected Ready on first load"),
    }

    let result2 = loader
        .load(&ctx, uri, SizeHint::default())
        .expect("cached svg should load");
    assert!(
        matches!(result2, ImagePoll::Ready { .. }),
        "second load should hit cache"
    );
}

#[test]
fn svg_loader_load_returns_cached_error() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();

    let uri = "https://example.com/broken.svg";
    let mut bucket = SvgCacheBucket {
        uri: uri.to_owned(),
        entries: Vec::new(),
    };
    bucket.entries.push(SvgCacheEntry {
        size_hint: SizeHint::default(),
        data: Entry {
            last_used: AtomicU64::new(0),
            result: Err("forced error".to_string()),
        },
    });
    loader.cache.lock().push(bucket);

    let result = loader.load(&ctx, uri, SizeHint::default());
    assert!(result.is_err(), "cached error should be returned");
}

#[test]
fn svg_loader_load_invalid_svg_returns_loading_error() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();
    KatanaSvgLoader::install(&ctx);

    let uri = "bytes://invalid.svg";
    ctx.include_bytes(uri, b"not valid svg at all");

    let result = loader.load(&ctx, uri, SizeHint::default());
    assert!(result.is_err(), "invalid SVG should produce LoadError");
}

#[test]
fn svg_loader_load_error_from_try_load_bytes() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();

    let result = loader.load(&ctx, "https://example.com/image.svg", SizeHint::default());
    assert!(result.is_err());
}

#[test]
fn test_load_data_uri_base64() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();
    let uri = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxIiBoZWlnaHQ9IjEiPjwvc3ZnPg==";
    let result = loader.load(&ctx, uri, SizeHint::default());
    assert!(result.is_ok());
}

#[test]
fn test_load_data_uri_percent_encoded() {
    let loader = KatanaSvgLoader::default();
    let ctx = Context::default();
    let uri = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%221%22%20height%3D%221%22%3E%3C%2Fsvg%3E";
    let result = loader.load(&ctx, uri, SizeHint::default());
    assert!(result.is_ok());
}
