#[test]
fn regular_file_capacity_stays_within_the_read_sentinel() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("capacity.pdf");
    let length = 3 * 1024 * 1024 + 1;
    std::fs::write(&path, vec![0x5a; length]).expect("generated file");

    let bytes = read_bounded_with_limit(&path, Some(BinaryDocumentFormat::Pdf), length)
        .expect("bounded read");

    assert_eq!(bytes.len(), length);
    assert!(bytes.capacity() <= length + 1);
}

#[test]
fn regular_capacity_hint_is_bounded_and_non_regular_hint_is_zero() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("hint.pdf");
    std::fs::write(&path, b"12345678").expect("generated file");
    let file = std::fs::File::open(&path).expect("opened file");
    assert_eq!(
        opened_file_capacity(file.metadata(), &path, None, 5).expect("bounded hint"),
        5
    );
    assert_eq!(
        opened_file_capacity(std::fs::metadata(directory.path()), &path, None, 5)
            .expect("non-regular hint"),
        0
    );
    std::fs::write(&path, b"").expect("truncate file");
    assert_eq!(
        opened_file_capacity(file.metadata(), &path, None, 5).expect("empty hint"),
        0
    );
}

#[cfg(unix)]
#[test]
fn non_regular_opened_file_remains_a_stream() {
    let bytes = read_bounded_with_limit(std::path::Path::new("/dev/null"), None, 4)
        .expect("non-regular stream");
    assert!(bytes.is_empty());
}

#[test]
fn opened_file_metadata_failure_is_not_silently_ignored() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("missing.pdf");
    let failure = opened_file_capacity(std::fs::metadata(&path), &path, None, 9)
        .expect_err("metadata failure");
    assert_eq!(failure.operation, "read");
    assert!(!failure.cause.is_empty());
}

#[test]
fn capacity_hint_does_not_hide_file_growth_past_the_limit() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("growing.pdf");
    std::fs::write(&path, b"123").expect("generated file");
    let file = std::fs::File::open(&path).expect("opened file");
    let capacity = opened_file_capacity(file.metadata(), &path, None, 5).expect("hint");
    std::fs::write(&path, b"123456789").expect("grow file");

    let failure = read_limited(file, &path, None, 4, capacity).expect_err("size limit");
    assert_eq!(failure.operation, "validate size");
    assert!(failure.cause.contains("5 bytes; limit is 4 bytes"));
}

#[test]
fn capacity_hint_does_not_pad_a_file_that_shrinks() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("shrinking.pdf");
    std::fs::write(&path, b"12345678").expect("generated file");
    let file = std::fs::File::open(&path).expect("opened file");
    let capacity = opened_file_capacity(file.metadata(), &path, None, 9).expect("hint");
    std::fs::write(&path, b"123").expect("shrink file");

    assert_eq!(
        read_limited(file, &path, None, 8, capacity).expect("actual EOF"),
        b"123"
    );
}
