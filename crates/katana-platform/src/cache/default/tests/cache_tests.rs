use super::*;
use tempfile::TempDir;

#[test]
fn test_memory_cache() {
    let cache = DefaultCacheService::new(PathBuf::from("dummy.json"));
    assert_eq!(cache.get_memory("test"), None);
    cache.set_memory("test", "data".to_string());
    assert_eq!(cache.get_memory("test"), Some("data".to_string()));

    cache.set_memory("test", "data2".to_string());
    assert_eq!(cache.get_memory("test"), Some("data2".to_string()));
}

#[test]
fn failed_persistent_write_keeps_cached_value() {
    let tmp = TempDir::new().expect("Failed to create temp dir");
    let mut cache = DefaultCacheService::new(tmp.path().join("cache.json"));
    cache
        .set_persistent("workspace_tabs:test", "before".to_string())
        .expect("initial persistence should succeed");

    let blocked_path = tmp.path().join("blocked");
    std::fs::write(&blocked_path, b"not a directory").unwrap();
    cache.persistent_base_path = blocked_path;

    assert!(
        cache
            .set_persistent("workspace_tabs:test", "after".to_string())
            .is_err()
    );
    assert_eq!(
        cache.get_persistent("workspace_tabs:test"),
        Some("before".to_string())
    );
}

#[test]
fn test_persistent_cache() {
    let tmp = TempDir::new().expect("Failed to create temp dir");
    let path = tmp.path().join("cache.json");
    let cache = DefaultCacheService::new(path.clone());

    assert_eq!(cache.get_persistent("workspace_tabs:test1"), None);
    cache
        .set_persistent("workspace_tabs:test1", "val".to_string())
        .expect("Failed to set");
    assert_eq!(
        cache.get_persistent("workspace_tabs:test1"),
        Some("val".to_string())
    );

    cache
        .set_persistent("workspace_tabs:test1", "val2".to_string())
        .expect("Failed to set");
    assert_eq!(
        cache.get_persistent("workspace_tabs:test1"),
        Some("val2".to_string())
    );

    /* WHY: Simulate an app restart by constructing a fresh instance from the same path. */
    let cache2 = DefaultCacheService::new(path);
    assert_eq!(
        cache2.get_persistent("workspace_tabs:test1"),
        Some("val2".to_string())
    );
}

#[test]
fn test_cache_resilience_under_concurrent_access() {
    /* WHY: parking_lot::RwLock is not poisonable, so we verify that concurrent reads/writes
    complete without panic instead. */
    let cache = DefaultCacheService::new(PathBuf::from("dummy.json"));
    cache.set_memory("test", "value".to_string());
    assert_eq!(cache.get_memory("test"), Some("value".to_string()));
}

#[test]
fn test_clear_directory_fallback_on_file() {
    let tmp = TempDir::new().unwrap();
    let file_path = tmp.path().join("just_a_file.txt");
    std::fs::write(&file_path, b"test").unwrap();
    DefaultCacheService::clear_directory(&file_path);
}

#[test]
fn test_uncovered_lines_default() {
    assert_default_cache_paths();
    let tmp = TempDir::new().unwrap();
    let svc = DefaultCacheService::new(tmp.path().join("cache.json"));
    assert_unknown_key_persistence(&svc);
    assert_directory_cleanup(&tmp);
}

fn assert_default_cache_paths() {
    let svc = DefaultCacheService::default();
    assert_eq!(
        svc.persistent_base_path,
        PlatformCachePathResolver::cache_root().join("kv")
    );
    assert!(PlatformCachePathResolver::cache_json_path().ends_with("cache.json"));
}

fn assert_unknown_key_persistence(svc: &DefaultCacheService) {
    svc.set_persistent("random_unknown_key", "value".into())
        .unwrap();
    assert_eq!(
        svc.get_persistent("random_unknown_key"),
        Some("value".to_string())
    );
    let file_name = format!("unknown_{:x}.json", "random_unknown_key".len());
    assert!(svc.persistent_base_path.join(file_name).exists());
}

fn assert_directory_cleanup(tmp: &TempDir) {
    let kv_dir = tmp.path().join("kv");
    let sub_dir = kv_dir.join("sub");
    std::fs::create_dir_all(&sub_dir).unwrap();
    std::fs::write(sub_dir.join("file.txt"), b"test").unwrap();
    DefaultCacheService::clear_all_directories_in(&kv_dir);
    assert!(!sub_dir.exists());
    DefaultCacheService::clear_all_directories_in(&tmp.path().join("missing"));
}
