use super::*;

#[test]
fn pending_updates_retain_only_the_final_registration_per_directory() {
    let root = tempfile::tempdir().expect("temporary directory");
    let (mut stream, receiver) = FileStream::queue();
    let first = root.path().join("first");
    let second = root.path().join("second");
    let register = Some(RecursiveMode::NonRecursive);
    stream.change(&first, register, true).unwrap();
    stream.change(&second, register, true).unwrap();
    stream.change(&first, None, true).unwrap();
    stream.change(&second, None, true).unwrap();
    stream.change(&second, register, true).unwrap();
    assert_eq!(receiver.try_iter().count(), 1);
    let pending = stream.pending.lock().unwrap();
    assert_eq!(pending.len(), 2);
    assert!(pending[&first].mode.is_none());
    assert_eq!(pending[&second].mode, register);
}

#[test]
fn disconnected_stream_reports_registration_failure() {
    let (mut stream, receiver) = FileStream::queue();
    drop(receiver);
    let path = tempfile::tempdir().expect("temporary directory");
    assert!(
        stream
            .change(path.path(), Some(RecursiveMode::NonRecursive), true)
            .is_err()
    );
}

#[test]
fn synchronous_registration_propagates_the_native_error() {
    let watcher = notify::recommended_watcher(|_| {}).expect("native watcher");
    let mut stream = FileStream::new(watcher).expect("stream");
    let root = tempfile::tempdir().expect("temporary directory");
    let absent = root.path().join("absent");
    assert!(
        stream
            .change(&absent, Some(RecursiveMode::NonRecursive), false)
            .is_err()
    );
}
