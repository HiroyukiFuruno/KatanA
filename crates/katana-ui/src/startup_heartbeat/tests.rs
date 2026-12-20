use super::StartupHeartbeat;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn heartbeat_write_failure_is_logged_by_real_subscriber_in_child_process() {
    const CHILD_SENTINEL: &str = "KATANA_STARTUP_HEARTBEAT_ERROR_CHILD_V1";
    if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
        record_failure_with_subscriber();
        return;
    }

    let heartbeat_directory = tempfile::tempdir().expect("heartbeat directory must exist");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup_heartbeat::tests::heartbeat_write_failure_is_logged_by_real_subscriber_in_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("KATANA_STARTUP_HEARTBEAT", heartbeat_directory.path())
            .env(CHILD_SENTINEL, "1")
            .output()
            .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "child heartbeat error test failed: stdout={stdout} stderr={stderr}"
    );

    assert_heartbeat_write_error(heartbeat_directory.path());
}

fn assert_heartbeat_write_error(directory: &std::path::Path) {
    let log = std::fs::read_to_string(directory.join("heartbeat.log"))
        .expect("child must capture the real tracing output");
    assert!(
        log.contains("failed to write startup heartbeat"),
        "captured tracing output did not contain the heartbeat write error: {log}"
    );
}

#[test]
fn heartbeat_contains_first_frame_and_monotonic_frame() {
    assert_eq!(StartupHeartbeat::contents(1), "first-frame\nframe=1\n");
    assert_eq!(StartupHeartbeat::contents(42), "first-frame\nframe=42\n");
}

#[test]
fn heartbeat_replacement_does_not_truncate_a_reader_held_snapshot() {
    let directory = tempfile::tempdir().expect("heartbeat test directory");
    let heartbeat_path = directory.path().join("heartbeat");
    super::write_frame(&heartbeat_path, 1).expect("initial heartbeat frame");

    let mut reader = std::fs::File::open(&heartbeat_path).expect("open held snapshot");
    super::write_frame(&heartbeat_path, 2).expect("replace heartbeat frame");

    reader
        .seek(SeekFrom::Start(0))
        .expect("rewind held snapshot");
    let mut held_snapshot = String::new();
    reader
        .read_to_string(&mut held_snapshot)
        .expect("read held snapshot");
    assert_eq!(held_snapshot, StartupHeartbeat::contents(1));
    assert_eq!(
        std::fs::read_to_string(&heartbeat_path).expect("read current heartbeat"),
        StartupHeartbeat::contents(2)
    );
}

#[test]
fn heartbeat_readers_observe_complete_monotonic_records_during_updates() {
    const FINAL_FRAME: u64 = 500;
    use std::sync::Arc;
    use std::thread;

    let directory = tempfile::tempdir().expect("heartbeat test directory");
    let heartbeat_path = directory.path().join("heartbeat");
    super::write_frame(&heartbeat_path, 1).expect("initial heartbeat frame");
    let done = Arc::new(AtomicBool::new(false));
    let start = Arc::new(Barrier::new(2));
    let reader_path = heartbeat_path.clone();
    let reader_done = Arc::clone(&done);
    let reader_start = Arc::clone(&start);
    let reader = thread::spawn(move || {
        observe_heartbeat_updates(&reader_path, &reader_done, &reader_start);
    });

    start.wait();
    for frame in 2..=FINAL_FRAME {
        super::write_frame(&heartbeat_path, frame).expect("publish heartbeat frame");
    }
    done.store(true, Ordering::Release);
    reader.join().expect("heartbeat reader thread");
    let final_contents = std::fs::read_to_string(&heartbeat_path).expect("read final heartbeat");
    assert_eq!(parse_frame(&final_contents), FINAL_FRAME);
}

fn observe_heartbeat_updates(path: &std::path::Path, done: &AtomicBool, start: &Barrier) {
    let mut previous = 0;
    start.wait();
    loop {
        let contents = std::fs::read_to_string(path).expect("read heartbeat during updates");
        let frame = parse_frame(&contents);
        assert!(
            frame >= previous,
            "heartbeat regressed: {previous} -> {frame}"
        );
        previous = frame;
        if done.load(Ordering::Acquire) {
            return;
        }
    }
}

fn parse_frame(contents: &str) -> u64 {
    let mut lines = contents.lines();
    assert_eq!(lines.next(), Some("first-frame"));
    let frame = lines
        .next()
        .and_then(|line| line.strip_prefix("frame="))
        .and_then(|frame| frame.parse().ok())
        .expect("heartbeat must contain a numeric frame line");
    assert_eq!(lines.next(), None);
    frame
}

#[test]
fn heartbeat_records_every_completed_frame_in_child_process() {
    const CHILD_SENTINEL: &str = "KATANA_STARTUP_HEARTBEAT_COMPLETED_FRAMES_CHILD_V1";
    if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
        assert_successive_frames();
        return;
    }

    let directory = tempfile::tempdir().expect("relative heartbeat directory");
    let output = std::process::Command::new(
        std::env::current_exe().expect("current test executable"),
    )
    .args([
        "--exact",
        "startup_heartbeat::tests::heartbeat_records_every_completed_frame_in_child_process",
        "--nocapture",
        "--test-threads=1",
    ])
    .current_dir(directory.path())
    .env("KATANA_STARTUP_HEARTBEAT", "relative-heartbeat")
    .env(CHILD_SENTINEL, "1")
    .output()
    .expect("run relative heartbeat child test");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "child completed-frame heartbeat test failed: stdout={stdout} stderr={stderr}"
    );
}

fn record_failure_with_subscriber() {
    let heartbeat_directory = std::env::var_os("KATANA_STARTUP_HEARTBEAT")
        .expect("child heartbeat directory must be provided");
    let log_path = std::path::PathBuf::from(&heartbeat_directory).join("heartbeat.log");
    let log_file = std::fs::File::create(&log_path).expect("log file must be created");
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(log_file)
        .try_init()
        .expect("child tracing subscriber must initialize");

    StartupHeartbeat::record_completed_frame();
}

fn assert_successive_frames() {
    let heartbeat_path = std::env::var_os("KATANA_STARTUP_HEARTBEAT")
        .expect("child heartbeat path must be provided");

    StartupHeartbeat::record_completed_frame();
    assert_eq!(
        std::fs::read_to_string(&heartbeat_path).expect("read relative first frame"),
        "first-frame\nframe=1\n"
    );
    StartupHeartbeat::record_completed_frame();
    assert_eq!(
        std::fs::read_to_string(&heartbeat_path).expect("read relative second frame"),
        "first-frame\nframe=2\n"
    );
}
