use super::*;
use crate::preview_pane::local_image_loader::LocalImageLoader;
use crate::preview_pane::local_image_loader::watcher::mac_changes::ImageChanges;
use crate::preview_pane::local_image_loader::watcher::tests::save_png;
use crate::preview_pane::local_image_loader::watcher::{Registration, Targets, WatchRequest};
use crate::preview_pane::local_image_loader::watcher_tests::wait_ready;
use std::collections::HashSet;
use std::sync::mpsc;
use std::time::Duration;

const PIXEL: [u8; 4] = [17, 23, 95, 255];

#[test]
fn first_png_decodes_while_file_stream_registration_is_still_queued() {
    let root = tempfile::tempdir().expect("image folder");
    let path = root.path().canonicalize().unwrap().join("first.png");
    save_png(&path, PIXEL);
    let (files, queued) = FileStream::queue();
    let (send, receive) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let mut watcher = ImageWatcher {
            directories: Some(DirectoryEvents::new(|_| {}).expect("directory queue")),
            files,
            changes: Some(ImageChanges::new()),
        };
        verify_first_pixel(&path, &mut watcher);
        send.send(()).unwrap();
    });
    /* WHY: OS 登録を消費する前に、実際の PNG の画素まで確定する必要がある。 */
    receive
        .recv_timeout(Duration::from_secs(5))
        .expect("first frame before FSEvents");
    queued
        .try_recv()
        .expect("FSEvents registration still pending");
    worker.join().unwrap();
}

fn verify_first_pixel(path: &Path, watcher: &mut ImageWatcher) {
    let loader = LocalImageLoader::default();
    Registration::register(
        WatchRequest {
            owner: Arc::downgrade(&loader.inner),
            path: path.to_owned(),
            generation: loader.generation(),
        },
        watcher,
        &mut HashSet::new(),
        &mut Targets::new(),
    );
    loader.poll(0);
    assert!(loader.ensure_watched(path).expect("watch accepted"));
    wait_ready(&loader, path, crate::theme_bridge::WHITE, PIXEL);
}
