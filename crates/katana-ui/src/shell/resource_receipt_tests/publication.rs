use super::*;
const CONTENT_HEIGHT: f32 = 2_048.0;
const SCROLL_Y: f32 = 48.5;
const HEIGHT: f32 = 700.0;
const WIDTH: f32 = 900.0;
const FRAME_GENERATION: u64 = 12;
const SESSION_EPOCH: u64 = 3;
const ADAPTER_ID: u64 = 9;
#[test]
fn receipt_preserves_html_adapter_identity_and_raw_geometry() {
    let directory = tempfile::tempdir().unwrap();
    let mut receipt = configured_receipt(directory.path());
    let observed = html_snapshot();
    receipt.record(observed, 12);

    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.path().join("latest.json")).unwrap())
            .unwrap();
    let observation = &value["html_observations"][0];
    assert_eq!(observation["source_uri"], "file:///fixture/example.html");
    assert_eq!(observation["katana_adapter_instance_id"], 9);
    assert_eq!(observation["katana_renderer_session_epoch"], 3);
    assert_eq!(observation["katana_frame_renderer_session_epoch"], 2);
    assert_eq!(observation["frame_generation"], 12);
    assert_eq!(observation["viewport_width"], 900.0);
    assert_eq!(observation["viewport_height"], 700.0);
    assert_eq!(observation["scroll_y"], 48.5);
    assert_eq!(observation["content_height"], 2_048.0);
    assert_eq!(observation["idle"], true);
}

fn html_snapshot() -> UiResourceSnapshot {
    let mut observed = snapshot();
    observed
        .html_observations
        .push(HtmlSurfaceReceiptObservation {
            source_uri: "file:///fixture/example.html".to_owned(),
            katana_adapter_instance_id: ADAPTER_ID,
            katana_renderer_session_epoch: SESSION_EPOCH,
            katana_frame_renderer_session_epoch: 2,
            frame_generation: FRAME_GENERATION,
            viewport_width: WIDTH,
            viewport_height: HEIGHT,
            scroll_y: SCROLL_Y,
            content_height: CONTENT_HEIGHT,
            idle: true,
            loaded_source: None,
        });
    observed
}
#[test]
fn capture_error_rejects_the_diagnostic_run_without_publishing_zeroes() {
    let directory = tempfile::tempdir().unwrap();
    let mut receipt = configured_receipt(directory.path());

    receipt.record_capture_error("non-finite HTML geometry".to_owned());

    assert!(receipt.failed);
    assert_eq!(receipt.sequence, 0);
    assert!(receipt.last_snapshot.is_none());
    assert!(!directory.path().join("latest.json").exists());
}

#[test]
fn unchanged_or_early_snapshot_does_not_publish() {
    let directory = tempfile::tempdir().unwrap();
    let mut receipt = configured_receipt(directory.path());
    let first = snapshot();
    assert!(receipt.begin_capture());
    receipt.record(first.clone(), 1);
    receipt.record(first, 1);
    assert_eq!(receipt.sequence, 1);
    let mut changed = snapshot();
    changed.document_surfaces[0].generation = 8;
    assert!(!receipt.begin_capture());
    assert_eq!(receipt.sequence, 1);
    receipt.last_capture_at = Some(Instant::now() - Duration::from_millis(100));
    assert!(receipt.begin_capture());
    receipt.record(changed, 1);
    assert_eq!(receipt.sequence, 2);
    let entries = std::fs::read_dir(directory.path()).unwrap().count();
    assert_eq!(
        entries, 1,
        "atomic replace must not retain a temporary receipt"
    );
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.path().join("latest.json")).unwrap())
            .unwrap();
    assert_eq!(value["seq"], 2);
}

#[test]
fn failed_publish_is_not_marked_as_sent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().to_path_buf();
    let mut receipt = configured_receipt(&path);
    std::fs::remove_dir(&path).unwrap();
    receipt.record(snapshot(), 1);
    assert_eq!(receipt.sequence, 0);
    assert!(receipt.last_snapshot.is_none());
    assert!(receipt.failed);
    receipt.record(snapshot(), 1);
    assert_eq!(receipt.sequence, 0, "failed diagnostic runs stay rejected");
}

#[cfg(unix)]
#[test]
fn receipt_file_is_private_on_posix() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let mut receipt = configured_receipt(directory.path());
    receipt.record(snapshot(), 1);
    let permissions = std::fs::metadata(directory.path().join("latest.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(permissions & 0o777, 0o600);
}
