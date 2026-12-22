#[test]
fn load_rejects_non_http_uri() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let ctx = Context::default();
    let result = loader.load(&ctx, "file:///tmp/image.svg");
    assert!(result.is_err());
}

#[test]
fn load_returns_cached_entry_from_memory() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let ctx = Context::default();
    let uri = "https://example.com/badge.svg";
    let file = sample_file();

    loader.get_cache_mutex().lock().push(HttpCacheEntry {
        uri: uri.to_owned(),
        entry: Poll::Ready(Ok(file.clone())),
    });

    let result = loader.load(&ctx, uri).expect("should hit memory cache");
    match result {
        BytesPoll::Ready { bytes, mime, .. } => {
            assert_eq!(bytes.as_ref(), &*file.bytes);
            assert_eq!(mime, file.mime);
        }
        _ => panic!("expected Ready from memory cache"),
    }
}

#[test]
fn load_triggers_fetch_for_uncached_uri() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let ctx = Context::default();
    let result = loader
        .load(&ctx, "https://example.com/new-badge.svg")
        .expect("should return Pending");
    assert!(matches!(result, BytesPoll::Pending { .. }));
}

#[test]
fn byte_size_accounts_for_all_entries() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let file = sample_file();

    {
        let mut cache = loader.get_cache_mutex().lock();
        cache.push(HttpCacheEntry {
            uri: "ok".to_owned(),
            entry: Poll::Ready(Ok(file.clone())),
        });
        cache.push(HttpCacheEntry {
            uri: "err".to_owned(),
            entry: Poll::Ready(Err("error msg".to_string())),
        });
        cache.push(HttpCacheEntry {
            uri: "pending".to_owned(),
            entry: Poll::Pending,
        });
    }

    let size = loader.byte_size();
    let expected =
        /* WHY: Pending contributes 0 */
        file.bytes.len() + file.mime.as_ref().map_or(0, String::len) + "error msg".len();
    assert_eq!(size, expected);
}

#[test]
fn has_pending_detects_pending_entries() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    assert!(!loader.has_pending());

    loader.get_cache_mutex().lock().push(HttpCacheEntry {
        uri: "pending".to_owned(),
        entry: Poll::Pending,
    });
    assert!(loader.has_pending());
}
