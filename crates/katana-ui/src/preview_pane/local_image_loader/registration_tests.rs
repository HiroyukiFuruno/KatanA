use super::*;
#[test]
fn successful_registration_clears_prior_watch_failure() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_root, path) = prepared_fixture_path(RED_PIXEL);
    let loader = LocalImageLoader::default();
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    let generation = loader.generation();
    seed_failed_registration(&loader, &path, generation);
    assert_registration_clears_failure(&loader, &path, generation);
}

fn assert_registration_clears_failure(loader: &LocalImageLoader, path: &Path, generation: u64) {
    loader
        .inner
        .invalidation_tx
        .send(WatchEvent::Registered(path.to_path_buf(), generation))
        .expect("registration event");
    loader.poll(0);
    assert!(loader.watch_error(path).is_none());
    wait_ready(loader, path, TEST_BACKGROUND, RED_PIXEL);
}

#[test]
fn watch_registration_failure_does_not_block_readable_image_request() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_root, path) = prepared_fixture_path(RED_PIXEL);
    let loader = LocalImageLoader::default();
    let generation = loader.generation();
    loader
        .inner
        .invalidation_tx
        .send(WatchEvent::Failed(
            path.clone(),
            "watch registration failed".to_owned(),
            generation,
        ))
        .expect("failure event");
    loader.poll(0);

    loader
        .inner
        .watch_errors
        .lock()
        .expect("watch failures lock")
        .get_mut(&path)
        .expect("watch failure")
        .deadline = Instant::now() + Duration::from_secs(WAIT_SECONDS * 2);

    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    assert!(loader.watch_error(&path).is_some());
}

#[test]
fn repeated_watch_failures_preserve_ready_until_reregistered() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let (_root, path) = prepared_fixture_path(RED_PIXEL);
    let loader = LocalImageLoader::default();
    wait_ready(&loader, &path, TEST_BACKGROUND, RED_PIXEL);
    let LocalImageStatus::Ready(initial) = loader.request(&path, TEST_BACKGROUND) else {
        panic!("initial image must be ready");
    };
    let generation = loader.generation();
    let old_revision = loader.path_revision(&path);
    assert_repeated_failures_keep_ready(&loader, &path, generation, &initial);
    assert_eq!(loader.watch_error(&path).as_deref(), Some("second failure"));

    save_png(&path, GREEN_PIXEL);
    loader
        .inner
        .invalidation_tx
        .send(WatchEvent::Registered(path.clone(), generation))
        .expect("registration event");
    loader.poll(0);
    assert!(loader.watch_error(&path).is_none());
    assert!(loader.path_revision(&path) > old_revision);
    assert_stale_result_is_ignored(&loader, &path, generation, old_revision);
}

fn assert_repeated_failures_keep_ready(
    loader: &LocalImageLoader,
    path: &Path,
    generation: u64,
    initial: &Arc<egui::ColorImage>,
) {
    for error in ["first failure", "second failure"] {
        loader
            .inner
            .invalidation_tx
            .send(WatchEvent::Failed(
                path.to_path_buf(),
                error.to_owned(),
                generation,
            ))
            .expect("failure event");
        loader.poll(0);
        let LocalImageStatus::Ready(current) = loader.request(path, TEST_BACKGROUND) else {
            panic!("watch failure must not hide ready image");
        };
        assert!(Arc::ptr_eq(initial, &current));
    }
}

fn assert_stale_result_is_ignored(
    loader: &LocalImageLoader,
    path: &Path,
    generation: u64,
    old_revision: u64,
) {
    loader
        .inner
        .result_tx
        .send(ResultMessage {
            key: RequestKey {
                path: path.to_path_buf(),
                background: TEST_BACKGROUND,
            },
            generation,
            revision: old_revision,
            source_bytes: 0,
            image: Ok(egui::ColorImage::new(
                [1, 1],
                vec![egui::Color32::from_rgba_unmultiplied(255, 0, 0, 255)],
            )),
        })
        .expect("stale result");
    loader.poll(0);
    wait_ready(loader, path, TEST_BACKGROUND, GREEN_PIXEL);
}

fn seed_failed_registration(loader: &LocalImageLoader, path: &Path, generation: u64) {
    loader
        .inner
        .invalidation_tx
        .send(WatchEvent::Failed(
            path.to_path_buf(),
            "watch registration failed".to_owned(),
            generation,
        ))
        .expect("failure event");
    loader.poll(0);
    assert!(matches!(
        loader.request(path, TEST_BACKGROUND),
        LocalImageStatus::Ready(_)
    ));
    loader
        .inner
        .invalidation_overflow
        .store(true, std::sync::atomic::Ordering::Release);
    loader.poll(0);
    assert!(loader.watch_error(path).is_some());
    assert!(matches!(
        loader.request(path, TEST_BACKGROUND),
        LocalImageStatus::Ready(_)
    ));
}
