use super::super::super::LocalDocumentIntake;
use super::super::super::pool::IntakePool;
use super::{FIFO_CANCEL_CHILD_ENV, TIMEOUT};
#[test]
fn cancelled_fifo_reads_release_workers_before_writer_eof() {
    use katana_core::system::ProcessService;

    let child_test = format!(
        "{}::cancelled_fifo_reads_child",
        module_path!().strip_prefix("katana_ui::").unwrap()
    );
    let executable = std::env::current_exe().unwrap();
    let output = ProcessService::create_command(executable.to_str().unwrap())
        .args(["--exact", &child_test, "--nocapture"])
        .env(FIFO_CANCEL_CHILD_ENV, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"));
}

fn block_readers(fifo_paths: &[std::path::PathBuf]) -> Vec<LocalDocumentIntake> {
    for path in fifo_paths {
        assert!(
            katana_core::system::ProcessService::create_command("mkfifo")
                .arg(path)
                .status()
                .unwrap()
                .success()
        );
    }

    let pending: Vec<_> = fifo_paths
        .iter()
        .map(|path| LocalDocumentIntake::start(path.clone(), false).unwrap())
        .collect();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while !pending
        .iter()
        .all(|request| request.request.sender_is_taken())
    {
        assert!(
            std::time::Instant::now() < deadline,
            "workers did not start"
        );
        std::thread::yield_now();
    }
    pending
}
fn wait_for_capacity() {
    let deadline = std::time::Instant::now() + TIMEOUT;
    loop {
        let active_count = IntakePool::global().shared.lock().unwrap().active.len();
        if active_count == 0 {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "cancelled FIFO reads kept both workers until writer EOF"
        );
        std::thread::yield_now();
    }
}
fn check_unrelated(directory: &std::path::Path) {
    let regular = directory.join("unrelated.pdf");
    std::fs::write(&regular, b"%PDF-1.7").unwrap();
    let unrelated = LocalDocumentIntake::start(regular, false).unwrap();
    let super::super::super::super::source_revision::IntakeOutcome::Loaded(mut source) =
        unrelated.result.recv_timeout(TIMEOUT).unwrap().unwrap()
    else {
        panic!("initial request must load source")
    };
    assert!(source.take_bytes().unwrap().starts_with(b"%PDF-"));
    assert!(!unrelated.request.is_cancelled());
}
#[test]
fn cancelled_fifo_reads_child() {
    if std::env::var_os(FIFO_CANCEL_CHILD_ENV).is_none() {
        return;
    }

    use std::io::Write;

    let directory = tempfile::tempdir().unwrap();
    let fifo_paths = [
        directory.path().join("first.pdf"),
        directory.path().join("second.pdf"),
    ];
    let pending = block_readers(&fifo_paths);
    /* WHY: writerのopen完了で実workerのFIFO openを確認し、取消前に読込開始を確定する。 */
    let mut writers: Vec<_> = fifo_paths
        .iter()
        .map(|path| std::fs::File::create(path).unwrap())
        .collect();
    drop(pending);

    for writer in &mut writers {
        if let Err(error) = writer.write_all(b"%PDF-1.7") {
            assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
        }
    }

    wait_for_capacity();
    check_unrelated(directory.path());
    drop(writers);
}
