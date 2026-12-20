use super::super::tests::{save_png, target};
use super::*;
use crate::preview_pane::local_image_loader::LocalImageLoader;
use std::fs::{File, FileTimes};
use std::time::SystemTime;

const FIXED_MTIME_SECS: u64 = 1234;

fn write_fixed_time(path: &Path, red: u8) {
    save_png(path, [red, 0, 0, u8::MAX]);
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(FIXED_MTIME_SECS);
    File::options()
        .write(true)
        .open(path)
        .expect("open PNG")
        .set_times(FileTimes::new().set_modified(time))
        .expect("restore mtime");
}

#[test]
fn missed_overwrite_recovers_once_and_unregister_stops_checks() {
    let root = tempfile::tempdir().expect("image dir");
    let dir = root.path().canonicalize().unwrap();
    let path = dir.join("image.png");
    write_fixed_time(&path, 255);
    let before = path.metadata().unwrap();
    let loader = LocalImageLoader::default();
    let mut targets = target(&loader, &path);
    let mut changes = ImageChanges::new();
    changes.observe(&path);
    write_fixed_time(&path, 127);
    let after = path.metadata().unwrap();
    assert_eq!(after.len(), before.len());
    assert_eq!(after.modified().unwrap(), before.modified().unwrap());
    let dirs = HashSet::from([dir]);
    changes.scan(&dirs, &mut targets);
    changes.scan(&dirs, &mut targets);
    loader.poll(0);
    assert_eq!(loader.path_revision(&path), 1);
    targets.clear();
    changes.scan(&dirs, &mut targets);
    assert!(changes.observed.is_empty());
}

#[test]
fn real_native_change_is_forwarded_but_late_duplicate_is_ignored() {
    let root = tempfile::tempdir().expect("image dir");
    let path = root.path().canonicalize().unwrap().join("image.png");
    let mut changes = ImageChanges::new();
    changes.observe(&path);
    write_fixed_time(&path, 255);
    let created = notify::Event::new(EventKind::Create(notify::event::CreateKind::File))
        .add_path(path.clone());
    let mut first = created.clone();
    changes.record_event(&mut first);
    assert_eq!(first.paths, [path.clone()]);
    let mut late = created.clone();
    changes.record_event(&mut late);
    let precise = path.metadata().unwrap().ctime_nsec() != 0;
    assert_eq!(late.paths.is_empty(), precise);
    let mut rescan = created.set_flag(notify::event::Flag::Rescan);
    changes.record_event(&mut rescan);
    assert_eq!(rescan.paths, [path]);
}
