use super::DirectoryEvents;
use notify::event::{ModifyKind, RemoveKind, RenameMode};
use notify::{Event, EventKind};
use std::sync::mpsc;
use std::time::Duration;

fn watch() -> (DirectoryEvents, mpsc::Receiver<notify::Result<Event>>) {
    let (tx, rx) = mpsc::channel();
    let watcher = DirectoryEvents::new(move |event| tx.send(event).expect("deliver event"))
        .expect("directory event queue");
    (watcher, rx)
}

#[test]
fn native_rename_is_delivered_without_the_file_stream() {
    let root = tempfile::tempdir().expect("temporary directory");
    let old = root.path().join("before");
    std::fs::create_dir(&old).expect("source directory");
    let (mut watcher, rx) = watch();
    watcher.add(&old).expect("watch original");
    watcher.add(&old).expect("replace registration");
    assert_eq!(watcher.files.len(), 1);
    assert_eq!(watcher.paths.lock().expect("paths").len(), 1);
    std::fs::rename(&old, root.path().join("after")).expect("rename");
    let event = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("rename within deadline")
        .expect("directory rename");
    assert_eq!(
        event.kind,
        EventKind::Modify(ModifyKind::Name(RenameMode::From))
    );
    assert_eq!(event.paths, [old]);
    drop(watcher);
    assert!(rx.try_recv().is_err());
}

#[test]
fn unsubscribe_drops_the_descriptor_and_does_not_steal_later_deletions() {
    let root = tempfile::tempdir().expect("temporary directory");
    let gone = root.path().join("gone");
    let live = root.path().join("live");
    let (mut watcher, rx) = watch();
    assert!(watcher.add(&gone).is_err());
    assert!(watcher.files.is_empty());
    for path in [&gone, &live] {
        std::fs::create_dir(path).expect("child directory");
        watcher.add(path).expect("watch directory");
    }
    watcher.remove(&gone);
    assert!(!watcher.files.contains_key(&gone));
    std::fs::remove_dir(gone).expect("delete detached");
    std::fs::remove_dir(&live).expect("delete watched");
    let event = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("delete within deadline")
        .expect("directory deletion");
    assert_eq!(event.kind, EventKind::Remove(RemoveKind::Folder));
    assert_eq!(event.paths, [live]);
    drop(watcher);
    assert!(rx.try_recv().is_err());
}
