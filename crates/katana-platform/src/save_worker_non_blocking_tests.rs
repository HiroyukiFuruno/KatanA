use super::*;

#[test]
fn enqueue_does_not_wait_for_a_slow_task() {
    let worker = Arc::new(SaveWorker::new("test-save-worker-non-blocking"));
    let release_tx = block_worker(&worker, "slow", || {});
    let (enqueued_tx, enqueued_rx) = mpsc::channel();
    let worker_for_enqueue = Arc::clone(&worker);
    std::thread::spawn(move || {
        enqueued_tx
            .send(worker_for_enqueue.enqueue("fast", || Ok(())))
            .unwrap();
    });
    assert!(
        enqueued_rx
            .recv_timeout(Duration::from_millis(200))
            .unwrap()
            .is_ok()
    );
    release_tx.send(()).unwrap();
    worker.flush().unwrap();
}
