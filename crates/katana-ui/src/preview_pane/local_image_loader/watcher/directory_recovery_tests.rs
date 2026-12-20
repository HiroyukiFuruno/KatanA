use super::super::{LocalImageLoader, watcher_tests::RGBA_CHANNELS};
use super::ImageWatcher;
use super::WatchRequest;
use super::backend::Backend;
use super::directory_recovery::DirectoryRecovery;
use super::events::notify_event;
use super::registration::{Registration, Targets, WatchTarget};
use super::tests::save_png;
use notify::{EventKind, Watcher};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

const RED_PIXEL: [u8; RGBA_CHANNELS] = [255, 0, 0, 255];
const BLUE_PIXEL: [u8; RGBA_CHANNELS] = [0, 0, 255, 255];
const NATIVE_EVENT_WAIT: Duration = Duration::from_secs(5);

fn add_target(targets: &mut Targets, loader: &LocalImageLoader, path: &Path) {
    targets.insert(
        path.to_path_buf(),
        vec![WatchTarget {
            owner: Arc::downgrade(&loader.inner),
            generation: loader.generation(),
            requested_path: path.to_path_buf(),
        }],
    );
}

fn next_event(
    events: &mpsc::Receiver<Result<notify::Event, notify::Error>>,
    message: &str,
    accept: impl Fn(&notify::Event) -> bool,
) -> notify::Event {
    let deadline = Instant::now() + NATIVE_EVENT_WAIT;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let event = events
            .recv_timeout(remaining)
            .expect(message)
            .expect("native watcher event");
        if accept(&event) {
            return event;
        }
    }
}
fn receive_removed_event(
    events: &mpsc::Receiver<Result<notify::Event, notify::Error>>,
    parent: &Path,
) -> notify::Event {
    next_event(events, "native parent removal event", |event| {
        matches!(event.kind, EventKind::Remove(_)) && event.paths.iter().any(|path| path == parent)
    })
}
fn receive_image_event(
    events: &mpsc::Receiver<Result<notify::Event, notify::Error>>,
    image_path: &Path,
) -> notify::Event {
    next_event(events, "native image change event", |event| {
        event.paths.iter().any(|path| path == image_path)
    })
}

struct RecoveryWatch {
    watcher: ImageWatcher,
    watched_dirs: HashSet<PathBuf>,
    targets: Targets,
    events: mpsc::Receiver<Result<notify::Event, notify::Error>>,
}
impl RecoveryWatch {
    fn new() -> Self {
        let (event_tx, event_rx) = mpsc::channel();
        let watcher = Backend::create(move |event| {
            let _ = event_tx.send(event);
        })
        .expect("image watcher");

        Self {
            watcher,
            watched_dirs: HashSet::new(),
            targets: Targets::new(),
            events: event_rx,
        }
    }
    fn watch_image(&mut self, loader: &LocalImageLoader, path: &Path) {
        Registration::register(
            WatchRequest {
                owner: Arc::downgrade(&loader.inner),
                path: path.to_path_buf(),
                generation: loader.generation(),
            },
            &mut self.watcher,
            &mut self.watched_dirs,
            &mut self.targets,
        );
        loader.poll(0);
    }
    fn add_live(&mut self, live: &LocalImageLoader, live_path: &Path) {
        add_target(&mut self.targets, live, live_path);
        let live_parent = live_path.parent().expect("live parent").to_path_buf();
        self.watcher
            .watch(&live_parent, notify::RecursiveMode::NonRecursive)
            .expect("live watch");
        self.watched_dirs.insert(live_parent);
    }
    fn recover_removed_parent(
        &mut self,
        removed: &LocalImageLoader,
        live: &LocalImageLoader,
        removed_parent: &Path,
        image_path: &Path,
        live_path: &Path,
    ) -> u64 {
        let Self {
            watcher,
            watched_dirs,
            targets,
            events,
        } = self;
        std::fs::remove_dir_all(removed_parent).expect("remove watched parent");
        let event = receive_removed_event(events, removed_parent);
        DirectoryRecovery::recover(&event, watcher, watched_dirs, targets);
        notify_event(event, targets);
        removed.poll(0);
        live.poll(0);
        let revision = removed.path_revision(image_path);
        assert!(revision > 0);
        assert!(!watched_dirs.contains(removed_parent));
        assert!(removed.watch_error(image_path).is_some());
        assert_eq!(live.path_revision(live_path), 0);
        assert!(live.watch_error(live_path).is_none());
        revision
    }

    fn overwrite(&mut self, removed: &LocalImageLoader, image_path: &Path, first_revision: u64) {
        self.watch_image(removed, image_path);
        while self.events.try_recv().is_ok() {}
        save_png(image_path, BLUE_PIXEL);
        let event = receive_image_event(&self.events, image_path);
        notify_event(event, &mut self.targets);
        removed.poll(0);
        assert!(removed.path_revision(image_path) > first_revision);
    }
}
fn image_fixture() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().expect("fixture directory");
    let parent = root.path().join("watched");
    std::fs::create_dir_all(&parent).expect("watched parent");
    let image_path = parent.join("image.png");
    save_png(&image_path, RED_PIXEL);
    let image_path = std::fs::canonicalize(&image_path).expect("image path");
    (root, image_path)
}
#[test]
fn recreated_watched_parent_receives_later_overwrite() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();

    let (_root, image_path) = image_fixture();
    let live_root = tempfile::tempdir().expect("live fixture directory");
    let live_path = live_root.path().join("live.png");
    save_png(&live_path, RED_PIXEL);
    let removed = LocalImageLoader::default();
    let live = LocalImageLoader::default();

    let mut watch = RecoveryWatch::new();
    let live_path = std::fs::canonicalize(&live_path).expect("live path");

    watch.watch_image(&removed, &image_path);
    watch.add_live(&live, &live_path);
    let removed_parent = image_path.parent().expect("image parent").to_path_buf();
    assert!(watch.watched_dirs.contains(&removed_parent));

    let first_revision =
        watch.recover_removed_parent(&removed, &live, &removed_parent, &image_path, &live_path);

    std::fs::create_dir_all(&removed_parent).expect("recreate watched parent");
    save_png(&image_path, RED_PIXEL);

    watch.overwrite(&removed, &image_path, first_revision);
    assert!(watch.targets.contains_key(&live_path));
    assert!(removed.watch_error(&image_path).is_none());
    assert!(live.watch_error(&live_path).is_none());
}
