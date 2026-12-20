use super::*;
use katana_core::document_source::BinaryDocumentFormat;
use std::os::unix::fs::OpenOptionsExt;
pub(super) fn create_inputs(
    directory: &std::path::Path,
    regular: &std::path::Path,
) -> [std::path::PathBuf; 2] {
    let fifos = [directory.join("first.pdf"), directory.join("second.pdf")];
    for fifo in &fifos {
        assert!(
            ProcessService::create_command("mkfifo")
                .arg(fifo)
                .status()
                .unwrap()
                .success()
        );
    }
    std::fs::write(regular, REGULAR_PDF).unwrap();
    fifos
}

pub(super) fn occupy_reads(fifos: &[std::path::PathBuf]) -> Vec<LocalDocumentIntake> {
    let active: Vec<_> = fifos
        .iter()
        .map(|path| LocalDocumentIntake::start(path.clone(), false).unwrap())
        .collect();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while !active
        .iter()
        .all(|pending| pending.request.sender_is_taken())
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    active
}

fn assert_capacity_failure(pane: &PreviewPane, phase: &str) {
    assert!(pane.document_intake.is_none());
    assert!(!pane.is_loading);
    let failure = pane
        .document_failure
        .as_ref()
        .expect("terminal capacity failure");
    assert_eq!(failure.operation, "start intake");
    assert!(
        failure.cause.contains("occupied by cancelled reads"),
        "{phase} intake failure was not a capacity failure: {failure:?}"
    );
}

pub(super) fn settle_intake(pane: &mut PreviewPane, regular: &std::path::Path, phase: &str) {
    let deadline = std::time::Instant::now() + TIMEOUT;
    loop {
        pane.poll_document_intake(&eframe::egui::Context::default());
        if pane.document_intake.is_none() {
            if pane.document_failure.is_some() {
                assert_capacity_failure(pane, phase);
            } else {
                assert_loaded(pane, regular);
            }
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "intake did not reach a terminal result"
        );
        std::thread::yield_now();
    }
}
fn assert_loaded(pane: &PreviewPane, regular: &std::path::Path) {
    let expected_revision = super::super::super::source_io::revision(REGULAR_PDF);
    let surface = pane
        .document_surface
        .as_ref()
        .expect("successful intake creates a document surface");
    assert!(!pane.is_loading);
    assert_eq!(
        surface.source.uri,
        url::Url::from_file_path(regular.canonicalize().unwrap())
            .unwrap()
            .to_string()
    );
    assert_eq!(surface.source.format, BinaryDocumentFormat::Pdf);
    assert_eq!(surface.source.mime, BinaryDocumentFormat::Pdf.mime());
    assert_eq!(surface.source.revision, expected_revision);
}
pub(super) fn wait_for_fifo_reader(
    fifo: &std::path::Path,
    deadline: std::time::Instant,
) -> std::io::Result<std::fs::File> {
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(fifo)
        {
            Ok(writer) => return Ok(writer),
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {
                if std::time::Instant::now() >= deadline {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        format!("FIFO reader did not rendezvous: {}", fifo.display()),
                    ));
                }
                std::thread::yield_now();
            }
            Err(error) => return Err(error),
        }
    }
}
pub(super) fn wait_for_reads_to_finish() {
    let deadline = std::time::Instant::now() + TIMEOUT;
    while !IntakePool::global()
        .shared
        .lock()
        .unwrap()
        .active
        .is_empty()
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
}

pub(super) fn verify_recovered_read(regular: &std::path::Path) {
    let expected_revision = super::super::super::source_io::revision(REGULAR_PDF);
    let pending = LocalDocumentIntake::start(regular.to_path_buf(), false).unwrap();
    let super::super::super::source_revision::IntakeOutcome::Loaded(mut source) = pending
        .result
        .recv_timeout(TIMEOUT)
        .unwrap()
        .expect("recovered regular read")
    else {
        panic!("recovered request must load source")
    };
    assert_eq!(
        source.descriptor().uri,
        url::Url::from_file_path(regular.canonicalize().unwrap())
            .unwrap()
            .to_string()
    );
    assert_eq!(source.format, BinaryDocumentFormat::Pdf);
    assert_eq!(source.mime, BinaryDocumentFormat::Pdf.mime());
    assert_eq!(source.revision, expected_revision);
    assert_eq!(source.take_bytes().unwrap(), REGULAR_PDF);
}
