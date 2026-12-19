use super::*;
#[test]
fn removed_directory_scope_preserves_unrelated_targets_and_file_removal() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let mut fixture = Fixture::new();
    let exact = fixture
        .exact_path
        .parent()
        .expect("exact parent")
        .to_path_buf();
    let unrelated = fixture
        .unrelated_path
        .parent()
        .expect("unrelated parent")
        .to_path_buf();
    DirectoryRecovery::recover(
        &Event::new(EventKind::Remove(notify::event::RemoveKind::Folder)).add_path(exact.clone()),
        &mut fixture.watcher,
        &mut fixture.watched_dirs,
        &fixture.targets,
    );
    fixture.exact_loader.poll(0);
    fixture.descendant_loader.poll(0);
    fixture.unrelated_loader.poll(0);
    assert_removed_directory_state(&fixture, &exact, &unrelated);

    verify_file_removal(&mut fixture, unrelated);
    verify_backend_failure(&mut fixture);
}
fn verify_file_removal(fixture: &mut Fixture, unrelated: PathBuf) {
    let mut file_only_dirs = HashSet::from([unrelated]);
    DirectoryRecovery::recover(
        &Event::new(EventKind::Remove(notify::event::RemoveKind::File))
            .add_path(fixture.unrelated_path.clone()),
        &mut fixture.watcher,
        &mut file_only_dirs,
        &fixture.targets,
    );
    assert_file_recovery_state(fixture, &file_only_dirs);
}
fn verify_backend_failure(fixture: &mut Fixture) {
    notify_error(&mut fixture.targets, "genuine backend failure".to_owned());
    fixture.unrelated_loader.poll(0);
    assert_eq!(
        fixture
            .unrelated_loader
            .watch_error(&fixture.unrelated_path)
            .as_deref(),
        Some("genuine backend failure")
    );
}
fn assert_removed_directory_state(fixture: &Fixture, exact: &Path, unrelated: &Path) {
    assert!(!fixture.watched_dirs.contains(exact));
    assert!(
        !fixture
            .watched_dirs
            .contains(fixture.descendant_path.parent().expect("descendant parent"),)
    );
    assert!(fixture.watched_dirs.contains(unrelated));
    assert!(
        fixture
            .exact_loader
            .watch_error(&fixture.exact_path)
            .is_some()
    );
    assert!(
        fixture
            .descendant_loader
            .watch_error(&fixture.descendant_path)
            .is_some()
    );
    verify_remaining_targets(fixture);
}
fn verify_remaining_targets(fixture: &Fixture) {
    assert_not_watched(
        &fixture.exact_loader,
        &fixture.exact_path,
        "exact watched paths lock",
    );
    assert_not_watched(
        &fixture.descendant_loader,
        &fixture.descendant_path,
        "descendant watched paths lock",
    );
    assert!(
        fixture
            .unrelated_loader
            .watch_error(&fixture.unrelated_path)
            .is_none()
    );
    assert!(fixture.targets.contains_key(&fixture.unrelated_path));
}
fn assert_file_recovery_state(fixture: &Fixture, file_only_dirs: &HashSet<PathBuf>) {
    assert!(file_only_dirs.contains(fixture.unrelated_path.parent().expect("unrelated parent"),));
    assert!(
        fixture
            .unrelated_loader
            .watch_error(&fixture.unrelated_path)
            .is_none()
    );
}

fn assert_not_watched(loader: &LocalImageLoader, path: &Path, lock_message: &str) {
    assert!(
        !loader
            .inner
            .watched_paths
            .lock()
            .expect(lock_message)
            .contains(path)
    );
}
