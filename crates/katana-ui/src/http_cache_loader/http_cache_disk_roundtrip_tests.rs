#[test]
fn cached_http_file_roundtrip_persists_bytes_and_mime() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let uri = "https://example.com/badge.svg";
    let file = sample_file();

    loader.write_to_disk(uri, &file).expect("write cache");
    let loaded = loader.read_from_disk(uri).expect("read cache");

    assert_eq!(&*loaded.bytes, &*file.bytes);
    assert_eq!(loaded.mime, file.mime);
}

#[test]
fn load_uses_disk_cache_without_network() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let uri = "https://example.com/badge.svg";
    let file = sample_file();
    let ctx = Context::default();

    loader.write_to_disk(uri, &file).expect("write cache");
    let result = loader.load(&ctx, uri).expect("bytes result");

    match result {
        BytesPoll::Ready { bytes, mime, .. } => {
            assert_eq!(bytes.as_ref(), &*file.bytes);
            assert_eq!(mime, file.mime);
        }
        BytesPoll::Pending { .. } => panic!("disk cache hit must be ready immediately"),
    }
}

#[test]
fn forget_removes_disk_cache_for_uri() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let uri = "https://example.com/badge.svg";
    let file = sample_file();
    let (body_path, meta_path) = loader.cache_paths(uri);

    loader.write_to_disk(uri, &file).expect("write cache");
    loader.forget(uri);

    assert!(!std::path::Path::new(&body_path).exists());
    assert!(!std::path::Path::new(&meta_path).exists());
}

#[test]
fn cache_persists_across_loader_instances() {
    let tmp = TempDir::new().expect("tempdir");
    let uri = "https://example.com/badge.svg";
    let file = sample_file();
    let first = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let second = PersistentHttpLoader::new(tmp.path().to_path_buf());

    first.write_to_disk(uri, &file).expect("write cache");
    let loaded = second.read_from_disk(uri).expect("read cache");

    assert_eq!(loaded.mime, file.mime);
    assert_eq!(&*loaded.bytes, &*file.bytes);
}
