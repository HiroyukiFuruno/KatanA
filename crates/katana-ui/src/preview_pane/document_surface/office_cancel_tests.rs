use super::{
    DocumentSessionError, DocumentSurfaceSource, DocumentWorkerCancellation, open_session, opened,
};
use katana_document_viewer::OfficeWorkerError;
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

const OPEN_LIMIT: Duration = Duration::from_secs(15);
const CLOSE_LIMIT: Duration = Duration::from_secs(5);

fn presentation() -> DocumentSurfaceSource {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/screenshot/fixtures/v0-22-38-multi-format/representative.pptx");
    let mut source = DocumentSurfaceSource::local(&fixture).expect("representative PPTX");
    source.conversion_cache = Some(Default::default());
    source
}

fn workers(system: &mut System) -> HashSet<Pid> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().without_tasks(),
    );
    let parent = Some(Pid::from_u32(std::process::id()));
    let children: Vec<_> = system
        .processes()
        .iter()
        .filter(|(_, p)| p.parent() == parent)
        .map(|(&pid, _)| pid)
        .collect();
    /* WHY: fork 直後のプロセス名は exec 後も残り得るので、子の実行ファイルを再取得する。 */
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&children),
        true,
        ProcessRefreshKind::nothing()
            .without_tasks()
            .with_exe(UpdateKind::Always),
    );
    children
        .into_iter()
        .filter(|&pid| system.process(pid).is_some_and(is_worker))
        .collect()
}

fn is_worker(process: &sysinfo::Process) -> bool {
    let name = process
        .exe()
        .and_then(Path::file_name)
        .unwrap_or_else(|| process.name());
    name.to_string_lossy().starts_with("kdv-office")
}

fn cancel_after_spawn(
    system: &mut System,
    baseline: &HashSet<Pid>,
    cancellation: &DocumentWorkerCancellation,
    finished: &AtomicBool,
) -> Option<(Pid, Instant)> {
    let deadline = Instant::now() + OPEN_LIMIT;
    while !finished.load(Ordering::Acquire) && Instant::now() < deadline {
        if let Some(&pid) = workers(system).difference(baseline).next() {
            let started = Instant::now();
            cancellation.cancel();
            return Some((pid, started));
        }
        std::thread::yield_now();
    }
    None
}

#[test]
fn cancelling_pptx_during_open_reaps_worker_and_allows_reopen() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let mut system = System::new().expect("process inspection");
    let baseline = workers(&mut system);
    let mut source = presentation();
    let cancellation = DocumentWorkerCancellation::default();
    let finished = AtomicBool::new(false);
    let (pid, started) = std::thread::scope(|scope| {
        let monitor =
            scope.spawn(|| cancel_after_spawn(&mut system, &baseline, &cancellation, &finished));
        let result = open_session(&mut source, &cancellation);
        finished.store(true, Ordering::Release);
        if let Err(error) = &result {
            eprintln!("PPTX open failed before cancellation: {error:?}");
        }
        let timing = monitor
            .join()
            .expect("monitor")
            .expect("real PPTX worker before first frame");
        assert!(result.expect("cancelled open").is_none());
        timing
    });
    assert!(!workers(&mut system).contains(&pid));
    assert!(started.elapsed() < CLOSE_LIMIT);
    eprintln!(
        "ISSUE386_OPEN_CANCEL worker_reaped=true elapsed_ms={}",
        started.elapsed().as_millis()
    );
    assert_reopens();
}

fn assert_reopens() {
    let mut reopened = open_session(&mut presentation(), &DocumentWorkerCancellation::default())
        .expect("PPTX reopened")
        .expect("new open must not be cancelled");
    assert!(reopened.frame().expect("PPTX frame").state.item_count > 0);
    reopened.close();
}

#[test]
fn wait_timeout_remains_a_visible_open_failure() {
    let timeout = DocumentSessionError::Office(OfficeWorkerError::WorkerTimedOut);
    assert!(opened(&presentation(), Err(timeout)).is_err());
}
