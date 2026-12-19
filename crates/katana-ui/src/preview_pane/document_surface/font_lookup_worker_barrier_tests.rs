use super::*;
#[path = "font_lookup_worker_barrier_channels.rs"]
mod channels;
use channels::BarrierChannels;
pub(super) fn run_barrier_worker() {
    let worker = spawn_barrier_worker();
    verify_barrier_start(&worker);
    verify_barrier_completion(&worker);
    wait_for_idle();
}

struct BarrierWorker {
    cancelled: Arc<AtomicBool>,
    first_started: mpsc::Receiver<(usize, usize)>,
    first_dropped: mpsc::Receiver<(usize, usize, bool)>,
    release: mpsc::Sender<()>,
    second_started: mpsc::Receiver<(usize, usize)>,
    second_dropped: mpsc::Receiver<(usize, usize, bool)>,
    second_started_tx: mpsc::Sender<(usize, usize)>,
    second_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
    other_started: mpsc::Receiver<(usize, usize)>,
    other_dropped: mpsc::Receiver<(usize, usize, bool)>,
    other_started_tx: mpsc::Sender<(usize, usize)>,
    other_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
}

fn verify_barrier_start(worker: &BarrierWorker) {
    assert_eq!(
        worker.first_started.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES)
    );
    worker.cancelled.store(true, Ordering::Release);
    enqueue_payload(
        worker.other_started_tx.clone(),
        worker.other_dropped_tx.clone(),
    );
    enqueue_payload(
        worker.second_started_tx.clone(),
        worker.second_dropped_tx.clone(),
    );
    assert_eq!(DocumentWorkerLifecycle::live_count(), 1);
    worker.release.send(()).unwrap();
}

fn verify_barrier_completion(worker: &BarrierWorker) {
    assert_eq!(
        worker.first_dropped.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES, true)
    );
    assert_eq!(
        worker.other_started.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES)
    );
    assert_eq!(
        worker.other_dropped.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES, false)
    );
    assert_eq!(
        worker.second_started.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES)
    );
    assert_eq!(
        worker.second_dropped.recv_timeout(DEADLINE).unwrap(),
        (1, PAYLOAD_BYTES, false)
    );
}

fn enqueue_first_worker(
    worker_cancelled: Arc<AtomicBool>,
    first_started_tx: mpsc::Sender<(usize, usize)>,
    first_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
    release_rx: mpsc::Receiver<()>,
) {
    FontLookupWorker::enqueue(
        Arc::clone(&worker_cancelled),
        Box::new(move || {
            let work = OwnedWork::new(worker_cancelled, first_dropped_tx);
            first_started_tx
                .send((DocumentWorkerLifecycle::live_count(), work.bytes.len()))
                .unwrap();
            release_rx.recv_timeout(DEADLINE).unwrap();
            drop(work);
        }),
    )
    .expect("font worker spawned");
}

fn spawn_barrier_worker() -> BarrierWorker {
    let cancelled = Arc::new(AtomicBool::new(false));
    let channels = BarrierChannels::new();
    let worker_cancelled = Arc::clone(&cancelled);
    enqueue_first_worker(
        worker_cancelled,
        channels.first_started_tx,
        channels.first_dropped_tx,
        channels.release_rx,
    );
    BarrierWorker {
        cancelled,
        first_started: channels.first_started_rx,
        first_dropped: channels.first_dropped_rx,
        release: channels.release_tx,
        second_started: channels.second_started_rx,
        second_dropped: channels.second_dropped_rx,
        second_started_tx: channels.second_started_tx,
        second_dropped_tx: channels.second_dropped_tx,
        other_started: channels.other_started_rx,
        other_dropped: channels.other_dropped_rx,
        other_started_tx: channels.other_started_tx,
        other_dropped_tx: channels.other_dropped_tx,
    }
}

fn enqueue_payload(
    started: mpsc::Sender<(usize, usize)>,
    dropped: mpsc::Sender<(usize, usize, bool)>,
) {
    let cancelled = Arc::new(AtomicBool::new(false));
    FontLookupWorker::enqueue(
        Arc::clone(&cancelled),
        Box::new(move || {
            let work = OwnedWork::new(cancelled, dropped);
            started
                .send((DocumentWorkerLifecycle::live_count(), work.bytes.len()))
                .unwrap();
            drop(work);
        }),
    )
    .unwrap();
}
