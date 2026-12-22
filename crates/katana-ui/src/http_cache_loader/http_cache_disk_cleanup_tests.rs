#[test]
fn load_returns_disk_cached_entry() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());
    let ctx = Context::default();
    let uri = "https://example.com/cached-badge.svg";
    let file = sample_file();

    loader.write_to_disk(uri, &file).expect("write disk cache");

    let result = loader.load(&ctx, uri).expect("should load from disk");
    match result {
        BytesPoll::Ready { bytes, mime, .. } => {
            assert_eq!(bytes.as_ref(), &*file.bytes);
            assert_eq!(mime, file.mime);
        }
        _ => panic!("expected Ready from disk cache"),
    }
}

#[test]
fn forget_all_on_nonexistent_dir_is_safe() {
    let tmp = TempDir::new().expect("tempdir");
    let cache_dir = tmp.path().join("nonexistent_subdir");
    let loader = PersistentHttpLoader::new(cache_dir);
    loader.forget_all();
}

#[test]
fn remove_cache_file_warns_on_non_not_found_error() {
    let tmp = TempDir::new().expect("tempdir");
    let dir_as_file = tmp.path().join("is_a_dir.bin");
    std::fs::create_dir(&dir_as_file).expect("mkdir");
    let meta = tmp.path().join("unused.json");
    HttpCacheDiskOps::remove_cache_file(&dir_as_file, &meta);
}

#[test]
fn forget_all_warns_on_non_not_found_io_error() {
    let tmp = TempDir::new().expect("tempdir");
    let file_as_dir = tmp.path().join("not_a_dir");
    std::fs::write(&file_as_dir, b"block").expect("write");
    let loader = PersistentHttpLoader::new(file_as_dir);
    loader.forget_all();
}

#[test]
fn process_fetch_response_warns_on_write_failure() {
    let tmp = TempDir::new().expect("tempdir");
    let cache_dir = tmp.path().join("readonly_cache");
    std::fs::create_dir(&cache_dir).expect("mkdir");
    let mut perms = std::fs::metadata(&cache_dir).expect("meta").permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&cache_dir, perms).expect("chmod");

    let uri = "https://example.com/write_fail.svg";
    let response = Ok(ehttp::Response {
        url: uri.to_string(),
        ok: true,
        status: 200,
        status_text: "OK".to_string(),
        headers: ehttp::Headers::new(&[("content-type", "image/svg+xml")]),
        bytes: b"<svg></svg>".to_vec(),
    });

    let result = HttpCacheFetchOps::process_fetch_response(uri, &cache_dir, response);
    assert!(
        result.is_ok(),
        "response should parse even if disk write fails"
    );

    let mut perms = std::fs::metadata(&cache_dir).expect("meta").permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&cache_dir, perms).expect("chmod restore");
}

#[test]
fn forget_all_handles_subdirs_and_clears_safely() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());

    let subdir = tmp.path().join("dummy_subdir");
    std::fs::create_dir(&subdir).expect("mkdir");
    let file_in_subdir = subdir.join("nested.bin");
    std::fs::write(&file_in_subdir, b"nested").expect("write nested");

    loader.forget_all();

    assert!(!subdir.exists(), "subdirectory should have been deleted");

    assert!(tmp.path().exists(), "root cache_dir should NOT be deleted");
}

#[test]
fn forget_all_warns_on_failed_subdir_deletion() {
    let tmp = TempDir::new().expect("tempdir");
    let loader = PersistentHttpLoader::new(tmp.path().to_path_buf());

    let subdir = tmp.path().join("protected_subdir");
    std::fs::create_dir(&subdir).expect("mkdir");

    let mut perms = std::fs::metadata(tmp.path()).expect("meta").permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(tmp.path(), perms).expect("chmod");

    loader.forget_all();

    let mut perms = std::fs::metadata(tmp.path()).expect("meta").permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(tmp.path(), perms).expect("chmod restore");
}
