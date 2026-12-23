#[test]
fn source_io_rejects_limit_and_reservation_overflow() {
    let path = std::path::Path::new("overflow.pdf");
    let failure = read_limited(std::io::empty(), path, None, usize::MAX, 0)
        .expect_err("read sentinel overflow");
    assert_eq!(failure.operation, "validate size");
    assert!(failure.cause.contains("overflow sentinel"));

    let failure = source_buffer(usize::MAX, path, None).expect_err("reservation overflow");
    assert_eq!(failure.operation, "read");
    assert!(!failure.cause.is_empty());

    let failure = read_limited(std::io::empty(), path, None, usize::MAX - 1, usize::MAX - 1)
        .expect_err("bounded reader propagates reservation overflow");
    assert_eq!(failure.operation, "read");
    assert!(!failure.cause.is_empty());
}

#[test]
fn actual_file_propagates_bound_and_reservation_overflow() {
    let path = std::path::Path::new("overflow.pdf");
    let file = tempfile::tempfile().expect("actual opened file");
    let failure = read_limited(file, path, None, usize::MAX, 0)
        .expect_err("actual file sentinel overflow");
    assert_eq!(failure.operation, "validate size");

    let file = tempfile::tempfile().expect("actual opened file");
    let failure = read_limited(file, path, None, usize::MAX - 1, usize::MAX - 1)
        .expect_err("actual file reservation overflow");
    assert_eq!(failure.operation, "read");
    assert!(!failure.cause.is_empty());
}

#[test]
fn source_io_does_not_accept_partial_bytes_after_a_read_failure() {
    let path = std::path::Path::new("failed.pdf");
    let reader = std::io::Cursor::new(b"123").chain(FailingReader);
    let failure = read_limited(reader, path, None, 8, 3).expect_err("partial read failure");
    assert_eq!(failure.operation, "read");
    assert!(failure.cause.contains("deterministic read failure"));
}

#[test]
fn file_url_rejects_a_relative_path() {
    let failure = file_url(
        std::path::Path::new("report.pdf"),
        BinaryDocumentFormat::Pdf,
    )
    .expect_err("relative file URL");

    assert_eq!(failure.operation, "canonicalize");
    assert!(failure.cause.contains("cannot be represented"));
}

#[test]
fn source_io_covers_success_open_read_and_size_failures() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("report.pdf");
    std::fs::write(&path, b"%PDF-1.7").expect("fixture");

    assert!(
        file_url(&path, BinaryDocumentFormat::Pdf)
            .expect("file URL")
            .starts_with("file://")
    );
    assert_eq!(
        read_bounded(&path, Some(BinaryDocumentFormat::Pdf)).expect("bounded read"),
        b"%PDF-1.7"
    );
    assert_eq!(
        read_bounded_with_limit(&path, Some(BinaryDocumentFormat::Pdf), 4)
            .expect_err("size limit")
            .operation,
        "validate size"
    );
    assert_eq!(
        read_bounded(&directory.path().join("missing.pdf"), None)
            .expect_err("open failure")
            .operation,
        "read"
    );
    assert!(revision(b"document").starts_with("sha256:"));
}

#[test]
fn source_io_covers_reader_and_remote_size_failures() {
    let path = std::path::Path::new("failed.pdf");
    let failure = read_limited(FailingReader, path, Some(BinaryDocumentFormat::Pdf), 8, 0)
        .expect_err("reader failure");
    assert_eq!(failure.operation, "read");
    assert!(failure.cause.contains("deterministic read failure"));

    assert!(enforce_remote_size("https://example.test/report.pdf", None, 0).is_ok());
    let failure = enforce_remote_size(
        "https://example.test/report.pdf",
        Some(BinaryDocumentFormat::Pdf),
        katana_core::document_source::MAX_BINARY_DOCUMENT_BYTES + 1,
    )
    .expect_err("remote size limit");
    assert_eq!(failure.operation, "validate size");
    assert!(failure.cause.contains("limit is"));
}
