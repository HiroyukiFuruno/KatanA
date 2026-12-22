#[test]
fn forget_all_clears_cache_and_disk() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let file = sample_file();

    loader
        .write_to_disk("https://example.com/a.svg", &file)
        .expect("write");
    loader.get_cache_mutex().lock().push(HttpCacheEntry {
        uri: "a".to_owned(),
        entry: Poll::Ready(Ok(file)),
    });

    loader.forget_all();
    assert!(loader.get_cache_mutex().lock().is_empty());
    assert!(tmp.path().exists());
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
}

#[test]
fn write_cached_file_for_uri_persists_to_disk() {
    let tmp = TempDir::new().expect("tempdir");
    let file = sample_file();
    let uri = "https://shields.io/badge.svg";

    HttpCacheDiskOps::write_cached_file_for_uri(tmp.path(), uri, &file).expect("write");

    let key = HttpCacheDiskOps::cache_key(uri);
    let body_path = tmp.path().join(format!("{key}.{CACHE_BODY_EXTENSION}"));
    let meta_path = tmp.path().join(format!("{key}.{CACHE_META_EXTENSION}"));
    assert!(body_path.exists());
    assert!(meta_path.exists());

    let loaded = HttpCacheDiskOps::read_cached_file(&body_path, &meta_path).expect("read back");
    assert_eq!(&*loaded.bytes, &*file.bytes);
    assert_eq!(loaded.mime, file.mime);
}

#[test]
fn remove_cache_file_tolerates_missing_files() {
    let tmp = TempDir::new().expect("tempdir");
    let body = tmp.path().join("nonexistent.bin");
    let meta = tmp.path().join("nonexistent.json");
    HttpCacheDiskOps::remove_cache_file(&body, &meta);
}
