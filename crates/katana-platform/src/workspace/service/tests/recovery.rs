use super::*;

#[test]
fn test_reload_refreshes_state_from_repository() {
    let initial = GlobalWorkspaceState {
        persisted: vec!["/initial".to_string()],
        histories: vec![],
        ..GlobalWorkspaceState::default()
    };
    let repo = InMemoryWorkspaceRepository::new(initial);
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));

    /* WHY: Mutate state directly without saving, then reload should revert to repo state */
    svc.state_mut().persisted.push("/local_only".to_string());
    assert_eq!(svc.state().persisted.len(), 2);

    svc.reload();
    svc.flush_pending().unwrap();
    svc.poll_reload();
    /* WHY: After reload, the service state should be the saved repository state again */
    assert_eq!(svc.state().persisted, vec!["/initial"]);
}

#[test]
fn test_is_ephemeral_delegates_to_repository() {
    let repo = InMemoryWorkspaceRepository::default();
    let svc = GlobalWorkspaceService::new(Box::new(repo));

    assert!(svc.is_ephemeral());
}

#[test]
fn poisoned_worker_reload_failure_is_reported_without_stuck_pending_state() {
    let worker = Arc::new(SaveWorker::new("test-workspace-reload-poison"));
    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({
        let worker = Arc::clone(&worker);
        move || worker.enqueue(PanickingKey, || Ok(()))
    }));
    assert!(panic_result.is_err());

    let mut svc = GlobalWorkspaceService::with_save_worker(
        Box::new(InMemoryWorkspaceRepository::default()),
        worker,
    );
    svc.reload();

    assert!(!svc.reload_pending());
    assert!(!svc.persistence_pending());
    let error = svc.take_pending_save_error().unwrap();
    assert!(error.contains("save worker lock poisoned"));
    assert!(!svc.save_succeeded());
}

#[test]
fn poisoned_worker_during_reload_is_reported_without_stuck_pending_state() {
    let (load_started_tx, load_started_rx) = mpsc::channel();
    let (load_gate_tx, load_gate_rx) = mpsc::channel();
    let (save_started_tx, _save_started_rx) = mpsc::channel();
    let (_save_gate_tx, save_gate_rx) = mpsc::channel();
    let repo = ControlledRepository::new(
        GlobalWorkspaceState::default(),
        load_started_tx,
        load_gate_rx,
        save_started_tx,
        save_gate_rx,
    );
    let worker = Arc::new(SaveWorker::new("test-workspace-reload-running-poison"));
    let mut svc = GlobalWorkspaceService::with_save_worker(Box::new(repo), Arc::clone(&worker));
    trigger_worker_panic(&worker, &mut svc, &load_started_rx);
    assert_reload_poisoned(&mut svc);
    load_gate_tx.send(()).unwrap();
}

#[test]
fn regression_poisoned_reload_result_lock_returns_error() {
    let (started, waiting) = mpsc::channel();
    let (resume, gate) = mpsc::channel();
    let repo = ControlledRepository::new(
        GlobalWorkspaceState::default(),
        started,
        gate,
        mpsc::channel().0,
        mpsc::channel().1,
    );
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));
    svc.reload();
    waiting.recv().unwrap();
    let (_, result) = svc.pending_reload.as_ref().unwrap();
    let poisoned = std::panic::catch_unwind(|| {
        let _guard = result.lock().unwrap();
        panic!("poison reload result");
    });
    resume.send(()).unwrap();
    assert!(poisoned.is_err());
    let error = svc.flush_pending().unwrap_err();
    assert!(error.to_string().contains("reload result lock poisoned"));
    assert!(!svc.save_succeeded());
}

fn trigger_worker_panic(
    worker: &Arc<SaveWorker>,
    svc: &mut GlobalWorkspaceService,
    started: &mpsc::Receiver<()>,
) {
    svc.reload();
    started.recv().unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({
        let worker = Arc::clone(worker);
        move || worker.enqueue(PanickingKey, || Ok(()))
    }));
    assert!(result.is_err());
}

fn assert_reload_poisoned(svc: &mut GlobalWorkspaceService) {
    svc.poll_reload();
    assert!(!svc.reload_pending());
    assert!(!svc.persistence_pending());
    assert!(
        svc.take_pending_save_error()
            .is_some_and(|error| error.contains("save worker lock poisoned"))
    );
}
