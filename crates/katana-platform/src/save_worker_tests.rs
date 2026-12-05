use super::SaveWorker;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

struct PanicKey;

impl Into<String> for PanicKey {
    fn into(self) -> String {
        panic!("test key conversion panic");
    }
}

#[test]
fn failed_operation_does_not_stop_later_queued_work() {
    let worker = SaveWorker::new("test-save-worker-panic");
    let (done_tx, done_rx) = mpsc::channel();
    worker
        .enqueue("broken", || panic!("test operation"))
        .unwrap();
    worker
        .enqueue("later", move || {
            done_tx.send(()).unwrap();
            Ok(())
        })
        .unwrap();
    assert!(done_rx.recv_timeout(Duration::from_secs(5)).is_ok());
    assert!(worker.flush().unwrap_err().to_string().contains("broken"));
}

#[test]
fn coalesces_pending_tasks_with_the_same_key() {
    let worker = SaveWorker::new("test-save-worker-coalesce");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let calls = Arc::new(Mutex::new(Vec::new()));

    let first_calls = Arc::clone(&calls);
    worker
        .enqueue("blocker", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            first_calls.lock().unwrap().push("blocker");
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();

    let stale_calls = Arc::clone(&calls);
    worker
        .enqueue("same", move || {
            stale_calls.lock().unwrap().push("stale");
            Ok(())
        })
        .unwrap();
    let latest_calls = Arc::clone(&calls);
    worker
        .enqueue("same", move || {
            latest_calls.lock().unwrap().push("latest");
            Ok(())
        })
        .unwrap();

    release_tx.send(()).unwrap();
    worker.flush().unwrap();
    assert_eq!(*calls.lock().unwrap(), vec!["blocker", "latest"]);
}

#[test]
fn preserves_order_between_distinct_pending_keys() {
    let worker = SaveWorker::new("test-save-worker-order");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let calls = Arc::new(Mutex::new(Vec::new()));

    let first_calls = Arc::clone(&calls);
    worker
        .enqueue("first", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            first_calls.lock().unwrap().push("first");
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();

    for key in ["second", "third"] {
        let calls = Arc::clone(&calls);
        worker
            .enqueue(key, move || {
                calls.lock().unwrap().push(key);
                Ok(())
            })
            .unwrap();
    }
    release_tx.send(()).unwrap();

    worker.flush().unwrap();
    assert_eq!(*calls.lock().unwrap(), vec!["first", "second", "third"]);
}

#[test]
fn coalescing_keeps_latest_update_after_intervening_key() {
    let worker = SaveWorker::new("test-save-worker-interleaved");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let calls = Arc::new(Mutex::new(Vec::new()));

    worker
        .enqueue("barrier", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();

    for (key, value) in [("a", "a1"), ("b", "b1"), ("a", "a2")] {
        let calls = Arc::clone(&calls);
        worker
            .enqueue(key, move || {
                calls.lock().unwrap().push(value);
                Ok(())
            })
            .unwrap();
    }
    release_tx.send(()).unwrap();
    worker.flush().unwrap();

    assert_eq!(*calls.lock().unwrap(), vec!["b1", "a2"]);
}

#[test]
fn coalesces_updates_behind_a_slow_task_before_they_run() {
    let worker = SaveWorker::new("test-save-worker-slow-prefix");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let slow_calls = Arc::clone(&calls);
    worker
        .enqueue("a", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            slow_calls.lock().unwrap().push("a");
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    for value in ["b1", "b2"] {
        let calls = Arc::clone(&calls);
        worker
            .enqueue("b", move || {
                calls.lock().unwrap().push(value);
                Ok(())
            })
            .unwrap();
    }
    release_tx.send(()).unwrap();
    worker.flush().unwrap();
    assert_eq!(*calls.lock().unwrap(), vec!["a", "b2"]);
}

#[test]
fn retains_failure_until_flush_and_allows_a_later_retry() {
    let worker = SaveWorker::new("test-save-worker-failure");
    worker
        .enqueue("retry", || Err(anyhow::anyhow!("first failure")))
        .unwrap();
    let error = worker.flush().unwrap_err().to_string();
    assert!(error.contains("retry"));
    assert!(error.contains("first failure"));
    assert!(worker.has_error_for("retry"));
    assert!(worker.take_error_for("retry").is_some());
    assert!(worker.take_error_for("retry").is_none());
    assert!(worker.has_error_for("retry"));

    worker.enqueue("retry", || Ok(())).unwrap();
    worker.flush().unwrap();
    assert!(!worker.has_error_for("retry"));
}

#[test]
fn keeps_unrelated_failures_when_one_error_is_notified() {
    let worker = SaveWorker::new("test-save-worker-error-keys");
    worker
        .enqueue("first", || Err(anyhow::anyhow!("first failure")))
        .unwrap();
    worker
        .enqueue("second", || Err(anyhow::anyhow!("second failure")))
        .unwrap();
    worker.flush().unwrap_err();

    assert!(worker.take_error_for("first").is_some());
    assert!(worker.has_error_for("second"));
    assert!(worker.take_error_for("second").is_some());
    assert!(worker.has_error_for("first"));
    assert!(worker.has_error_for("second"));
}

#[test]
fn enqueue_does_not_wait_for_a_slow_task() {
    let worker = Arc::new(SaveWorker::new("test-save-worker-non-blocking"));
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    worker
        .enqueue("slow", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();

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
