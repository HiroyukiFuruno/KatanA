use super::*;

#[test]
fn drop_drains_pending_tasks_before_joining() {
    let (completed_tx, completed_rx) = mpsc::channel();
    {
        let worker = SaveWorker::new("test-save-worker-drop");
        worker
            .enqueue("pending", move || {
                completed_tx.send(()).unwrap();
                Ok(())
            })
            .unwrap();
    }
    completed_rx.recv_timeout(Duration::from_secs(1)).unwrap();
}

#[test]
fn takes_unfiltered_error_with_the_default_prefix() {
    let worker = SaveWorker::new("test-save-worker-take-error");
    worker
        .enqueue("source", || Err(anyhow::anyhow!("save failed")))
        .unwrap();
    worker.flush().unwrap_err();
    assert!(worker.has_unreported_error_for("source"));
    assert_eq!(worker.take_error().as_deref(), Some("source: save failed"));
    assert!(!worker.has_unreported_error_for("source"));
    assert!(worker.take_error().is_none());
}

#[test]
fn drop_joins_worker_after_enqueue_key_conversion_poison() {
    let worker = SaveWorker::new("test-save-worker-poison-cleanup");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    worker
        .enqueue("blocker", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    release_tx.send(()).unwrap();
    worker.flush().unwrap();
    let worker_state = Arc::clone(&worker.state);
    let panic = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let _ = worker.enqueue(PanicKey, || Ok(()));
    }));
    assert!(panic.is_err());
    drop(worker);
    assert_eq!(Arc::strong_count(&worker_state), 1);
}
