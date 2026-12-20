use super::*;

#[test]
fn poll_reload_keeps_completed_registration_until_worker_finishes() {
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
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));

    svc.reload();
    load_started_rx.recv().unwrap();
    /* WHY: 読み込み中の結果を破棄せず、次の確認まで保持する。 */
    svc.poll_reload();
    assert!(svc.reload_pending());

    load_gate_tx.send(()).unwrap();
    svc.flush_pending().unwrap();
    assert!(svc.persistence_pending());
    svc.poll_reload();
    assert!(!svc.reload_pending());
}

#[test]
fn state_mut_cancels_stale_reload_result() {
    let (load_started_tx, load_started_rx) = mpsc::channel();
    let (load_gate_tx, load_gate_rx) = mpsc::channel();
    let (save_started_tx, _save_started_rx) = mpsc::channel();
    let (_save_gate_tx, save_gate_rx) = mpsc::channel();
    let repo = ControlledRepository::new(
        GlobalWorkspaceState {
            persisted: vec!["/disk".into()],
            ..GlobalWorkspaceState::default()
        },
        load_started_tx,
        load_gate_rx,
        save_started_tx,
        save_gate_rx,
    );
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));
    svc.reload();
    load_started_rx.recv().unwrap();
    svc.state_mut().persisted.push("/local".into());
    load_gate_tx.send(()).unwrap();
    svc.flush_pending().unwrap();
    svc.poll_reload();
    assert_eq!(svc.state().persisted, vec!["/disk", "/local"]);
    assert!(!svc.reload_pending());
}

#[test]
fn stale_reload_is_reregistered_and_applied_after_the_next_poll() {
    let (load_started_tx, load_started_rx) = mpsc::channel();
    let (load_gate_tx, load_gate_rx) = mpsc::channel();
    let (save_started_tx, _save_started_rx) = mpsc::channel();
    let (_save_gate_tx, save_gate_rx) = mpsc::channel();
    let repo = ControlledRepository::new(
        GlobalWorkspaceState {
            persisted: vec!["/disk".into()],
            ..GlobalWorkspaceState::default()
        },
        load_started_tx,
        load_gate_rx,
        save_started_tx,
        save_gate_rx,
    );
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));
    trigger_stale_reload(&mut svc, &load_started_rx, &load_gate_tx);
    assert_eq!(svc.state().persisted, vec!["/disk"]);
    assert!(!svc.reload_pending());
}

fn trigger_stale_reload(
    svc: &mut GlobalWorkspaceService,
    started: &mpsc::Receiver<()>,
    gate: &mpsc::Sender<()>,
) {
    svc.reload();
    started.recv().unwrap();
    svc.reload();
    gate.send(()).unwrap();
    svc.flush_pending().unwrap();
    svc.poll_reload();
    assert!(svc.reload_pending());
    svc.flush_pending().unwrap();
    svc.poll_reload();
}

#[test]
fn failed_save_remains_dirty_until_retry_succeeds() {
    let (load_started_tx, _load_started_rx) = mpsc::channel();
    let (_load_gate_tx, load_gate_rx) = mpsc::channel();
    let (save_started_tx, save_started_rx) = mpsc::channel();
    let (save_gate_tx, save_gate_rx) = mpsc::channel();
    let repo = ControlledRepository::new(
        GlobalWorkspaceState::default(),
        load_started_tx,
        load_gate_rx,
        save_started_tx,
        save_gate_rx,
    );
    let mut svc = GlobalWorkspaceService::new(Box::new(repo));
    svc.state_mut().persisted.push("/dirty".into());
    svc.save().unwrap();
    assert_eq!(save_started_rx.recv().unwrap(), 0);
    save_gate_tx.send(()).unwrap();
    assert!(svc.flush_pending().is_err());
    assert!(svc.take_pending_save_error().is_some());
    svc.reload();
    assert_eq!(svc.state().persisted, vec!["/dirty"]);
    assert!(!svc.persistence_pending());
    svc.enqueue_save().unwrap();
    assert_eq!(save_started_rx.recv().unwrap(), 1);
    svc.flush_pending().unwrap();
    assert!(svc.save_succeeded());
    assert_eq!(svc.state().persisted, vec!["/dirty"]);
}
