use super::source::DocumentSurfaceSource;
use katana_core::document_source::BinaryDocumentFormat;

#[cfg(feature = "external-fixture-acceptance")]
#[path = "external_fixture_tests.rs"]
mod external_fixture_tests;
#[path = "queue_tests.rs"]
mod queue_tests;

#[test]
fn remote_source_keeps_final_url_and_validated_format() {
    let mut source = DocumentSurfaceSource::remote(
        "https://example.test/report.pdf".to_owned(),
        Some("application/pdf"),
        b"%PDF-1.7".to_vec(),
    )
    .expect("valid PDF source");

    assert_eq!(source.uri, "https://example.test/report.pdf");
    assert_eq!(source.mime, "application/pdf");
    assert_eq!(source.format, BinaryDocumentFormat::Pdf);
    assert_eq!(source, source.descriptor());
    assert_eq!(
        b"%PDF-1.7".as_slice(),
        source.take_bytes().expect("source bytes").as_slice()
    );
    assert!(source.take_bytes().is_err());
}

#[test]
fn local_source_keeps_canonical_identity_revision_and_bytes() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("report.PDF");
    std::fs::write(&path, b"%PDF-1.7").expect("PDF fixture");

    let mut source = DocumentSurfaceSource::local(&path).expect("local PDF source");

    assert_eq!(source.format, BinaryDocumentFormat::Pdf);
    assert_eq!(source.mime, BinaryDocumentFormat::Pdf.mime());
    assert_eq!(
        source.uri,
        url::Url::from_file_path(path.canonicalize().expect("canonical path"))
            .expect("file URL")
            .to_string()
    );
    assert!(source.revision.starts_with("sha256:"));
    assert_eq!(source.take_bytes().expect("source bytes"), b"%PDF-1.7");
}

#[test]
fn local_source_rejects_a_missing_file() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let missing = directory.path().join("missing.pdf");
    assert_eq!(
        DocumentSurfaceSource::local(&missing)
            .expect_err("missing document")
            .operation,
        "canonicalize"
    );
}

#[test]
fn local_source_rejects_an_unsupported_file() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let unsupported = directory.path().join("notes.txt");
    std::fs::write(&unsupported, b"plain text").expect("text fixture");
    assert_eq!(
        DocumentSurfaceSource::local(&unsupported)
            .expect_err("unsupported document")
            .operation,
        "classify"
    );
}

#[test]
fn local_source_rejects_a_signature_mismatch() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let malformed = directory.path().join("report.pdf");
    std::fs::write(&malformed, b"not a PDF").expect("malformed fixture");
    assert_eq!(
        DocumentSurfaceSource::local(&malformed)
            .expect_err("signature mismatch")
            .operation,
        "validate"
    );
}

#[test]
fn local_reader_stops_at_the_configured_limit() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("oversized.pdf");
    std::fs::write(&path, b"12345").expect("fixture");

    let failure =
        super::source_io::read_bounded_with_limit(&path, Some(BinaryDocumentFormat::Pdf), 4)
            .expect_err("oversized source");

    assert_eq!("validate size", failure.operation);
    assert!(failure.cause.contains("5 bytes; limit is 4 bytes"));
}

#[test]
fn remote_source_rejects_metadata_and_signature_mismatches() {
    let uri = "https://example.test/downloads/report.pdf?revision=4";
    let failure = DocumentSurfaceSource::remote(
        uri.to_owned(),
        Some("application/pdf"),
        b"not-a-pdf".to_vec(),
    );

    assert_eq!(uri, failure.expect_err("signature mismatch").document);
}

#[cfg(feature = "external-fixture-acceptance")]
fn external_office_worker() -> std::path::PathBuf {
    let worker = std::env::var_os("KATANA_KDV_OFFICE_WORKER")
        .map(std::path::PathBuf::from)
        .expect("external acceptance must name the packaged release office worker");
    assert!(
        worker.is_file(),
        "external acceptance office worker is missing: {}",
        worker.display()
    );
    worker
}
#[cfg(feature = "external-fixture-acceptance")]
#[test]
fn external_document_fixture_dir_reports_typed_first_frame_results() {
    let Some(directory) =
        std::env::var_os("KATANA_DOCUMENT_FIXTURE_DIR").map(std::path::PathBuf::from)
    else {
        return;
    };
    let paths = external_fixture_tests::document_paths(&directory);
    let worker = external_office_worker();
    let mut failures = Vec::new();
    for path in paths {
        match external_fixture_tests::external_fixture_first_frame(&path, &worker) {
            Ok(result) => eprintln!("KATANA_DOCUMENT_ACCEPTANCE result=ok {result}"),
            Err(error) => {
                eprintln!(
                    "KATANA_DOCUMENT_ACCEPTANCE result=error path={} cause={error}",
                    path.display()
                );
                failures.push(format!("{}: {error}", path.display()));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "external document failures:\n{}",
        failures.join("\n")
    );
}
