use super::{LocalDocumentIntake, pool::IntakePool};
use crate::preview_pane::PreviewPane;
use katana_core::system::ProcessService;
#[path = "local_intake_capacity_helpers.rs"]
mod helpers;
use helpers::*;

const CHILD_ENV: &str = "KATANA_INTAKE_CAPACITY_CHILD";
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
const REGULAR_PDF: &[u8] = include_bytes!(
    "../../../../../scripts/screenshot/fixtures/v0-22-38-multi-format/representative.pdf"
);

#[test]
fn cancelled_fifo_reads_terminate_pending_requests_and_recover_capacity() {
    let child_test = format!(
        "{}::fifo_capacity_child",
        module_path!().strip_prefix("katana_ui::").unwrap()
    );
    let executable = std::env::current_exe().unwrap();
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    /* WHY: pipe満杯による待機を避け、子の停止期限まで出力を保持する。 */
    let child = ProcessService::create_command(executable.to_str().unwrap())
        .args(["--exact", &child_test, "--nocapture"])
        .env(CHILD_ENV, "1")
        .stdout(stdout.reopen().unwrap())
        .stderr(stderr.reopen().unwrap())
        .spawn()
        .unwrap();
    let mut child = CapacityChild(child);
    let status = child.wait_until_deadline();
    let stdout = std::fs::read_to_string(stdout.path()).unwrap();
    let stderr = std::fs::read_to_string(stderr.path()).unwrap();
    assert!(
        status.is_some_and(|status| status.success()),
        "capacity child failed or exceeded deadline: stdout={stdout} stderr={stderr}"
    );
    assert!(stdout.contains("running 1 test"));
}

struct CapacityChild(std::process::Child);

impl CapacityChild {
    fn wait_until_deadline(&mut self) -> Option<std::process::ExitStatus> {
        let deadline = std::time::Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = self.0.try_wait().expect("capacity child status") {
                return Some(status);
            }
            if std::time::Instant::now() >= deadline {
                self.0.kill().expect("stop capacity child at deadline");
                self.0.wait().expect("reap capacity child at deadline");
                return None;
            }
            std::thread::yield_now();
        }
    }
}

impl Drop for CapacityChild {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

fn connect_writers(fifos: &[std::path::PathBuf]) -> Vec<std::fs::File> {
    /* WHY: sender取得だけでは取消前にFIFOのopenへ到達したことを保証できない。 */
    fifos
        .iter()
        .map(|fifo| wait_for_fifo_reader(fifo, std::time::Instant::now() + TIMEOUT).unwrap())
        .collect()
}
#[test]
fn fifo_capacity_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let regular = directory.path().join("regular.pdf");
    let fifos = create_inputs(directory.path(), &regular);
    let mut active = occupy_reads(&fifos);
    let writers = connect_writers(&fifos);
    let mut queued = PreviewPane::default();
    queued.full_render_document_path(&regular, false);
    assert!(queued.document_intake.is_some());
    drop(active.pop());
    assert!(
        IntakePool::global()
            .capacity_failure_cause(&active[0].request)
            .is_none()
    );
    settle_intake(&mut queued, &regular, "queued");
    let mut later = PreviewPane::default();
    later.full_render_document_path(&regular, false);
    settle_intake(&mut later, &regular, "later");
    assert!(IntakePool::global().failure_cause().is_none());
    drop(active);
    /* WHY: 取消前に接続したwriterを閉じ、read待機へEOFを通知する。 */
    drop(writers);
    wait_for_reads_to_finish();
    verify_recovered_read(&regular);
}

#[test]
fn cancellation_before_fifo_open_returns_a_bounded_rendezvous_failure() {
    let directory = tempfile::tempdir().unwrap();
    let regular = directory.path().join("regular.pdf");
    let fifos = create_inputs(directory.path(), &regular);
    let cancellation =
        super::super::source_revision::SourceRevisionOps::load(&fifos[0], None, || true)
            .unwrap_err();
    assert!(cancellation.cause.contains("cancelled"));
    let error = wait_for_fifo_reader(&fifos[0], std::time::Instant::now()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    /* WHY: reader不在以外のI/O障害を待機扱いして隠蔽しない。 */
    let error = wait_for_fifo_reader(
        &directory.path().join("missing.pdf"),
        std::time::Instant::now(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn uncontended_regular_pdf_intake_reaches_surface() {
    let directory = tempfile::tempdir().unwrap();
    let regular = directory.path().join("uncontended.pdf");
    std::fs::write(&regular, REGULAR_PDF).unwrap();
    let mut pane = PreviewPane::default();
    pane.full_render_document_path(&regular, false);

    settle_intake(&mut pane, &regular, "uncontended");
    assert!(pane.document_failure.is_none());
    assert!(pane.document_surface.is_some());
}
