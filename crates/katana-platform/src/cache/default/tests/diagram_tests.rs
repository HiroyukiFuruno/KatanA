use super::*;
use std::sync::Mutex;
use tempfile::TempDir;

static DIAGRAM_CACHE_CLEAR_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_clear_diagram_cache() {
    let _guard = DIAGRAM_CACHE_CLEAR_LOCK
        .lock()
        .expect("lock diagram cache clear");
    let tmp = TempDir::new().expect("Failed to create temp dir");
    let path = tmp.path().join("cache.json");
    let cache = cache_with_diagram(&path);
    let diagram_key = "diagram:/dummy/path:drawio:dark:abc123hash";
    assert_diagram_file_exists(&tmp, &cache, diagram_key);
    cache.clear_diagram_cache();
    assert_diagram_cache_cleared(&tmp, &cache, diagram_key);
}

fn cache_with_diagram(path: &std::path::Path) -> DefaultCacheService {
    let cache = DefaultCacheService::new(path.to_path_buf());
    cache
        .set_persistent(
            "diagram:/dummy/path:drawio:dark:abc123hash",
            "svg data".to_string(),
        )
        .expect("Failed to set");
    cache
}

fn assert_diagram_file_exists(tmp: &TempDir, cache: &DefaultCacheService, diagram_key: &str) {
    assert_eq!(
        cache.get_persistent(diagram_key),
        Some("svg data".to_string())
    );
    let found_file = std::fs::read_dir(tmp.path().join("kv"))
        .unwrap()
        .flatten()
        .any(|entry| entry.file_name().to_string_lossy().starts_with("diagram_"));
    assert!(found_file);
}

fn assert_diagram_cache_cleared(tmp: &TempDir, cache: &DefaultCacheService, diagram_key: &str) {
    assert_eq!(cache.get_persistent(diagram_key), None);
    let remaining_diagrams = std::fs::read_dir(tmp.path().join("kv"))
        .unwrap()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("diagram_"))
        .count();
    assert_eq!(remaining_diagrams, 0, "Diagram file was not deleted");
}

#[test]
fn test_clear_diagram_cache_removes_temporary_renderer_images() {
    let _guard = DIAGRAM_CACHE_CLEAR_LOCK
        .lock()
        .expect("lock diagram cache clear");
    let tmp = TempDir::new().expect("Failed to create temp dir");
    let path = tmp.path().join("cache.json");
    let cache = DefaultCacheService::new(path);
    let mermaid_cache = std::env::temp_dir().join("katana_mermaid_cache");
    let drawio_cache = std::env::temp_dir().join("katana_drawio_cache");
    std::fs::create_dir_all(&mermaid_cache).expect("mkdir mermaid");
    std::fs::create_dir_all(&drawio_cache).expect("mkdir drawio");
    std::fs::write(mermaid_cache.join("diagram.png"), "png").expect("write mermaid");
    std::fs::write(drawio_cache.join("diagram.png"), "png").expect("write drawio");

    cache.clear_diagram_cache();

    assert!(!mermaid_cache.exists(), "Mermaid render cache remained");
    assert!(!drawio_cache.exists(), "Draw.io render cache remained");
}

#[test]
fn test_clear_all_directories() {
    let _guard = DIAGRAM_CACHE_CLEAR_LOCK
        .lock()
        .expect("lock diagram cache clear");
    DefaultCacheService::clear_all_directories();
}
