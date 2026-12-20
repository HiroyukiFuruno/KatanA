#[path = "resource_receipt_tests/publication.rs"]
mod publication;
use super::ResourceReceiptState;
use crate::{
    app_state::AppState,
    shell::{
        KatanaApp,
        resource_snapshot::{
            DocumentSurfaceIdentity, HtmlSurfaceReceiptObservation, UiResourceSnapshot,
            completed_frame_capture_count_for_test, reset_completed_frame_capture_count_for_test,
        },
    },
};
use std::{
    ffi::OsString,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

fn snapshot() -> UiResourceSnapshot {
    UiResourceSnapshot {
        document_surfaces: vec![DocumentSurfaceIdentity {
            uri: "file:///fixture/example.xlsx".to_owned(),
            generation: 7,
        }],
        ..UiResourceSnapshot::default()
    }
}

fn make_app() -> KatanaApp {
    KatanaApp::new(AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    ))
}

fn configured_receipt(path: &std::path::Path) -> ResourceReceiptState {
    ResourceReceiptState::configuration(
        true,
        Some(path.to_path_buf()),
        Some(OsString::from("run-1")),
    )
    .unwrap()
    .unwrap()
}

#[test]
fn disabled_completed_frame_callback_does_not_capture() {
    let mut app = make_app();
    app.resource_receipt = None;
    reset_completed_frame_capture_count_for_test();
    app.record_completed_frame_resources();
    assert_eq!(completed_frame_capture_count_for_test(), 0);
}

#[test]
fn capture_counter_is_scoped_to_its_calling_thread() {
    reset_completed_frame_capture_count_for_test();
    std::thread::spawn(|| {
        let app = make_app();
        let _ = UiResourceSnapshot::capture(&app);
        assert_eq!(completed_frame_capture_count_for_test(), 1);
    })
    .join()
    .unwrap();
    assert_eq!(completed_frame_capture_count_for_test(), 0);
}

#[test]
fn disabled_configuration_never_creates_a_writer() {
    assert!(
        ResourceReceiptState::configuration(false, None, None)
            .unwrap()
            .is_none()
    );
    assert!(
        ResourceReceiptState::configuration(
            false,
            Some(PathBuf::from("/existing/run-owned-dir")),
            Some(OsString::from("run-1")),
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn receipt_uses_real_file_and_preserves_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut receipt = configured_receipt(directory.path());
    receipt.record(snapshot(), 12);
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.path().join("latest.json")).unwrap())
            .unwrap();
    assert_eq!(value["run_id"], "run-1");
    assert_eq!(value["seq"], 1);
    assert_eq!(
        value["document_surfaces"][0]["uri"],
        "file:///fixture/example.xlsx"
    );
    assert_eq!(value["document_surfaces"][0]["generation"], 7);
}

#[test]
fn invalid_directory_or_run_id_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("not-a-directory");
    std::fs::write(&file, b"x").unwrap();
    assert!(
        ResourceReceiptState::configuration(true, Some(file), Some(OsString::from("run-1")),)
            .is_err()
    );
    for run_id in ["not allowed".to_owned(), "a".repeat(65)] {
        assert!(
            ResourceReceiptState::configuration(
                true,
                Some(directory.path().to_path_buf()),
                Some(OsString::from(run_id)),
            )
            .is_err()
        );
    }
}
