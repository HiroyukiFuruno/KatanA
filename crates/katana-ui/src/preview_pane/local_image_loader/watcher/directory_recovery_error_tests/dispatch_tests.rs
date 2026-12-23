use super::{DispatchFixture, not_found};
use notify::Error;

#[test]
fn repeated_anonymous_not_found_after_recovery_overflows_without_failing_live_targets() {
    /* WHY: FSEventsの再登録が別テストの初回登録と競合し、画像の待機期限を消費する。 */
    #[cfg(target_os = "macos")]
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let mut fixture = DispatchFixture::new();
    std::fs::remove_dir_all(&fixture.old).expect("remove nested watched root");

    fixture.process(Err(not_found()));
    assert!(!fixture.watched_dirs.contains(&fixture.old));
    assert!(!fixture.watched_dirs.contains(&fixture.nested));
    fixture.exact.poll(0);
    fixture.descendant.poll(0);
    fixture.other.poll(0);
    assert_recovered_targets(&fixture);

    fixture.process(Err(not_found()));
    fixture.other.poll(0);
    assert_live_unrelated_target(&fixture);
}

fn assert_recovered_targets(fixture: &DispatchFixture) {
    assert!(
        fixture
            .exact
            .watch_error(&fixture.old.join("exact.png"))
            .is_some()
    );
    assert!(
        fixture
            .descendant
            .watch_error(&fixture.nested.join("nested.png"))
            .is_some()
    );
    assert_live_unrelated_target(fixture);
    assert!(
        fixture
            .watched_dirs
            .iter()
            .all(|directory| directory.is_dir())
    );
}

fn assert_live_unrelated_target(fixture: &DispatchFixture) {
    assert!(fixture.watched_dirs.contains(&fixture.unrelated));
    assert!(
        fixture
            .other
            .watch_error(&fixture.unrelated.join("other.png"))
            .is_none()
    );
}

#[test]
fn non_anonymous_errors_continue_to_fail_targets() {
    #[cfg(target_os = "macos")]
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let mut fixture = DispatchFixture::new();
    let path = fixture.unrelated.join("other.png");
    let missing = fixture._root.path().join("pathful-missing");
    let mut pathful_not_found = not_found();
    pathful_not_found.paths.push(missing);
    let errors = [
        Error::io(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
        Error::io(std::io::Error::from(std::io::ErrorKind::Other)),
        Error::generic("opaque backend error"),
        Error::path_not_found(),
        pathful_not_found,
    ];

    for error in errors {
        assert_error_fails(&mut fixture, &path, error);
    }
}

fn assert_error_fails(fixture: &mut DispatchFixture, path: &std::path::Path, error: Error) {
    fixture.other.clear_watch_state(path);
    let expected = error.to_string();
    fixture.process(Err(error));
    fixture.other.poll(0);
    assert_eq!(
        fixture.other.watch_error(path).as_deref(),
        Some(expected.as_str())
    );
}
