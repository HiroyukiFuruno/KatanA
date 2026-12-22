fn assert_healthy(loader: &LocalImageLoader, path: &Path) {
    assert!(loader.watch_error(path).is_none());
}
