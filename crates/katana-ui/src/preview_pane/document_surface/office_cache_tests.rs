use super::office_cache::OfficeCache;
use super::source::DocumentSurfaceSource;
use super::worker_session::open_session;
use super::worker_support::office_worker_executable;
use katana_document_viewer::{
    DocumentFrame, OfficeWorkerConfig, PersistentOfficeViewerSession, ViewerSource,
};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/screenshot/fixtures/v0-22-38-multi-format")
        .join(name)
}

fn first_frame(path: &Path, cache: Option<&OfficeCache>, label: &str) -> DocumentFrame {
    let start = Instant::now();
    let mut source = DocumentSurfaceSource::local(path).expect("local Office document");
    source.conversion_cache = cache.cloned();
    let mut session = open_session(&mut source, &Default::default())
        .expect("open")
        .expect("active session");
    let frame = session.frame().expect("first frame");
    eprintln!(
        "OFFICE_FRAME {label} elapsed_us={}",
        start.elapsed().as_micros()
    );
    session.close();
    frame
}

fn assert_hit(path: &Path, cache: &OfficeCache) -> PathBuf {
    let mut source = DocumentSurfaceSource::local(path).expect("local document");
    let worker = OfficeWorkerConfig::new(office_worker_executable(&source).expect("worker"));
    let ViewerSource::Office(input) = source.take_viewer_source().expect("validated") else {
        panic!("expected Office");
    };
    cache.with_cache(|store| {
        let store = store.expect("private cache");
        let directory = store.directory().to_owned();
        let session = PersistentOfficeViewerSession::open(input, worker, store).expect("probe");
        assert!(session.conversion_cache_hit());
        directory
    })
}

fn used(cache: &OfficeCache) -> u64 {
    cache.with_cache(|store| store.expect("cache").used_bytes().expect("usage"))
}

#[test]
fn cached_docx_reopens_with_identical_frame_and_invalidates_changed_source() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let dir = tempfile::tempdir().expect("workspace");
    let path = dir.path().join("same.docx");
    std::fs::copy(fixture("representative.docx"), &path).expect("first copy");
    let original = std::fs::read(&path).expect("original");
    let cache = OfficeCache::default();
    let direct = first_frame(&path, None, "direct");
    let first = first_frame(&path, Some(&cache), "cold");
    assert!(direct == first);
    let size = used(&cache);
    assert!(size > 0);
    let directory = assert_hit(&path, &cache);
    let warm = first_frame(&path, Some(&cache), "warm");
    assert!(first == warm);
    assert_eq!(size, used(&cache));
    assert_eq!(original, std::fs::read(&path).expect("unchanged"));
    std::fs::copy(fixture("data-descriptor.docx"), &path).expect("replace");
    let changed = first_frame(&path, Some(&cache), "changed");
    assert!(used(&cache) > size);
    assert!(changed == first_frame(&path, None, "changed-direct"));
    cache.shutdown();
    assert!(!directory.exists());
    cache.with_cache(|store| assert!(store.is_none()));
}

#[test]
fn corrupt_cache_does_not_hide_the_document_or_change_the_source() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let path = fixture("representative.docx");
    let cache = OfficeCache::default();
    let expected = first_frame(&path, Some(&cache), "before-corruption");
    let directory = assert_hit(&path, &cache);
    let entries = std::fs::read_dir(&directory).expect("cache entries");
    let artifact = entries
        .map(|entry| entry.expect("artifact").path())
        .find(|path| path.file_name().is_some_and(|name| name != ".lock"))
        .expect("cached document");
    std::fs::write(artifact, b"broken").expect("corrupt");
    assert!(first_frame(&path, Some(&cache), "recovery") == expected);
    cache.shutdown();
    assert!(!directory.exists());
}

#[test]
fn preview_file_opens_office_with_visible_content() {
    let path = std::env::var_os("KATANA_TEST_PREVIEW_OFFICE")
        .map(PathBuf::from)
        .unwrap_or_else(|| fixture("representative.docx"));
    verify_office_preview(&path);
}

#[test]
fn spreadsheet_and_presentation_previews_include_visible_content() {
    for name in ["representative.xlsx", "representative.pptx"] {
        verify_office_preview(&fixture(name));
    }
}

fn verify_office_preview(path: &Path) {
    let frame = first_frame(path, None, "local-preview");
    assert!(frame == first_frame(path, None, "reopened-preview"));
    if let Some(grid) = frame.surface.grid() {
        assert!(!grid.cells.is_empty());
    } else {
        let page = frame.surface.page().expect("Office page");
        const RGBA_BYTES: usize = 4;
        assert_eq!(
            page.rgba.len(),
            (page.width * page.height) as usize * RGBA_BYTES
        );
        let mut pixels = page.rgba.chunks_exact(RGBA_BYTES);
        let first = pixels.next().expect("first pixel");
        assert!(pixels.any(|pixel| pixel != first));
    }
}

/* WHY: 開いているディレクトリを改名できる Unix のファイルシステムで保存先消失を再現する。 */
#[cfg(unix)]
#[test]
fn pptx_reopens_after_temporary_conversion_directory_disappears() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let path = fixture("representative.pptx");
    let cache = OfficeCache::default();
    let expected = first_frame(&path, Some(&cache), "initial-pptx");
    let directory = assert_hit(&path, &cache);
    let isolated = tempfile::tempdir().expect("isolated cache location");
    let moved = isolated.path().join("moved");
    std::fs::rename(&directory, &moved).expect("make the cache path unavailable");
    assert!(first_frame(&path, Some(&cache), "missing-cache") == expected);
    std::fs::rename(&moved, &directory).expect("restore the cache path");
    assert_eq!(assert_hit(&path, &cache), directory);
    cache.shutdown();
    assert!(!directory.exists());
}
