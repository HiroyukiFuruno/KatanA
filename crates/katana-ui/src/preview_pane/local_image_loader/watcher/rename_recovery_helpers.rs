fn recover(fixture: &mut RenameFixture, event: Event) {
    DirectoryRecovery::recover(
        &event,
        &mut fixture.watcher,
        &mut fixture.watched_dirs,
        &fixture.targets,
    );
}

fn assert_failed(loader: &LocalImageLoader, path: &Path) {
    assert!(loader.watch_error(path).is_some());
}

include!("rename_assertions.rs");
