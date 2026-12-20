use super::*;
use crate::cache::PersistentEntryEnvelope;
use tempfile::TempDir;

#[test]
fn test_legacy_migration() {
    let tmp = TempDir::new().unwrap();
    let cache_json_path = tmp.path().join("cache.json");
    let kv_dir = tmp.path().join("kv");
    let legacy_json = r#"{
        "entries": [
            ["workspace_tabs:test_ws", "some_value"]
        ]
    }"#;
    assert_invalid_legacy_removed(&cache_json_path, &kv_dir);
    assert_valid_legacy_migrated(&cache_json_path, &kv_dir, legacy_json);
    assert_failed_legacy_migration_keeps_file(&tmp, legacy_json);
    assert_edge_paths();
}

fn assert_invalid_legacy_removed(cache_json_path: &std::path::Path, kv_dir: &std::path::Path) {
    std::fs::write(cache_json_path, b"invalid json data").unwrap();
    let _ = DefaultCacheService::init_and_migrate(cache_json_path, kv_dir);
    assert!(!cache_json_path.exists());
}

fn assert_valid_legacy_migrated(
    cache_json_path: &std::path::Path,
    kv_dir: &std::path::Path,
    legacy_json: &str,
) {
    std::fs::write(cache_json_path, legacy_json).unwrap();
    let map = DefaultCacheService::init_and_migrate(cache_json_path, kv_dir);
    assert!(!cache_json_path.exists());
    assert_eq!(map.len(), 1);
    assert_eq!(map.first().unwrap().0, "workspace_tabs:test_ws");
    assert_eq!(map.first().unwrap().1, "some_value");
}

fn assert_failed_legacy_migration_keeps_file(tmp: &TempDir, legacy_json: &str) {
    let bad_kv_dir = tmp.path().join("file_as_dir");
    std::fs::write(&bad_kv_dir, b"not a dir").unwrap();
    let path3 = tmp.path().join("cache3.json");
    std::fs::write(&path3, legacy_json).unwrap();
    let _ = DefaultCacheService::init_and_migrate(&path3, &bad_kv_dir);
    assert!(path3.exists());
    let bad_rename_dir = tmp.path().join("bad_rename_dir");
    std::fs::create_dir_all(&bad_rename_dir).unwrap();
    let target_file_name = PersistentKey::from_raw_key("workspace_tabs:test_ws")
        .unwrap()
        .target_filename()
        .unwrap();
    std::fs::create_dir_all(bad_rename_dir.join(target_file_name)).unwrap();
    let path4 = tmp.path().join("cache4.json");
    std::fs::write(&path4, legacy_json).unwrap();
    let _ = DefaultCacheService::init_and_migrate(&path4, &bad_rename_dir);
    assert!(path4.exists());
}

fn assert_edge_paths() {
    let _edge_1 = DefaultCacheService::new(PathBuf::from("file_only.json"));
    let _edge_2 = DefaultCacheService::new(PathBuf::from(""));
    let _edge_3 = DefaultCacheService::new(PathBuf::from("/"));
}

#[test]
fn test_legacy_kv_migration_and_deduplication() {
    let tmp = TempDir::new().unwrap();
    let kv_dir = tmp.path().join("kv");
    std::fs::create_dir_all(&kv_dir).unwrap();
    let cache_json_path = tmp.path().join("cache.json");
    let key = PersistentKey::WorkspaceTabs {
        workspace_path: PathBuf::from("/test/path"),
    };
    let (legacy_path, canonical_path) = write_legacy_kv_entries(&kv_dir, &key);
    let map = DefaultCacheService::init_and_migrate(&cache_json_path, &kv_dir);
    assert_eq!(map.len(), 1);
    assert_eq!(map.first().unwrap().1, "stale_data");
    assert!(!legacy_path.exists());
    assert!(canonical_path.exists());
    write_duplicate_legacy_kv_entries(&legacy_path, &canonical_path, &key);
    let map = DefaultCacheService::init_and_migrate(&cache_json_path, &kv_dir);
    assert_eq!(map.len(), 1);
    assert!(!legacy_path.exists());
}

fn write_legacy_kv_entries(kv_dir: &std::path::Path, key: &PersistentKey) -> (PathBuf, PathBuf) {
    let canonical_filename = key.target_filename().unwrap();
    let legacy_path = kv_dir.join("workspace_tabs_abcedfg12345.json");
    let canonical_path = kv_dir.join(canonical_filename);
    let env = PersistentEntryEnvelope {
        storage_version: 1,
        key: key.clone(),
        value: "stale_data".to_string(),
    };
    std::fs::write(&legacy_path, serde_json::to_string(&env).unwrap()).unwrap();
    (legacy_path, canonical_path)
}

fn write_duplicate_legacy_kv_entries(
    legacy_path: &std::path::Path,
    canonical_path: &std::path::Path,
    key: &PersistentKey,
) {
    let env = PersistentEntryEnvelope {
        storage_version: 1,
        key: key.clone(),
        value: "stale_data".to_string(),
    };
    let bad_env = PersistentEntryEnvelope {
        storage_version: 1,
        key: key.clone(),
        value: "stale_data2".to_string(),
    };
    std::fs::write(canonical_path, serde_json::to_string(&env).unwrap()).unwrap();
    std::fs::write(legacy_path, serde_json::to_string(&bad_env).unwrap()).unwrap();
    let parent = legacy_path.parent().unwrap();
    std::fs::write(
        parent.join("workspace_tabs_unrenamable.json"),
        serde_json::to_string(&bad_env).unwrap(),
    )
    .unwrap();
    std::fs::write(
        parent.join("workspace_tabs_bad_canonical.json"),
        serde_json::to_string(&bad_env).unwrap(),
    )
    .unwrap();
}
