use super::super::save_worker::SaveWorker;
use super::repository::GlobalWorkspaceRepository;
use super::types::GlobalWorkspaceState;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

mod reload;

static NEXT_WORKSPACE_SERVICE_ID: AtomicU64 = AtomicU64::new(1);

pub struct GlobalWorkspaceService {
    state: GlobalWorkspaceState,
    repository: Arc<dyn GlobalWorkspaceRepository>,
    save_queue: Arc<SaveWorker>,
    ephemeral: bool,
    queue_prefix: String,
    reload_pending: bool,
    reload_enqueue_error: Option<String>,
    enqueue_failed: AtomicBool,
    reload_generation: u64,
    pending_reload: Option<(u64, Arc<std::sync::Mutex<Option<GlobalWorkspaceState>>>)>,
}

impl GlobalWorkspaceService {
    pub fn new(repository: Box<dyn GlobalWorkspaceRepository>) -> Self {
        Self::with_save_worker(
            repository,
            Arc::new(SaveWorker::new("katana-workspace-save-worker")),
        )
    }

    pub fn with_save_worker(
        repository: Box<dyn GlobalWorkspaceRepository>,
        save_queue: Arc<SaveWorker>,
    ) -> Self {
        let state = repository.load();
        let ephemeral = repository.is_ephemeral();
        let repository: Arc<dyn GlobalWorkspaceRepository> = repository.into();
        Self {
            state,
            save_queue,
            repository,
            ephemeral,
            queue_prefix: format!(
                "global:{}/",
                NEXT_WORKSPACE_SERVICE_ID.fetch_add(1, Ordering::Relaxed)
            ),
            reload_pending: false,
            reload_enqueue_error: None,
            enqueue_failed: AtomicBool::new(false),
            reload_generation: 0,
            pending_reload: None,
        }
    }

    pub fn state(&self) -> &GlobalWorkspaceState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut GlobalWorkspaceState {
        /* WHY: 読み戻し中の古い結果で、新しい操作を上書きしない。 */
        self.reload_generation = self.reload_generation.wrapping_add(1);
        self.reload_pending = false;
        self.pending_reload = None;
        &mut self.state
    }

    #[allow(clippy::missing_errors_doc)]
    pub fn save(&self) -> anyhow::Result<()> {
        let repository = Arc::clone(&self.repository);
        let state = self.state.clone();
        let result = self.save_queue.enqueue(
            format!("{}global-workspace", self.queue_prefix),
            move || repository.save(&state),
        );
        self.enqueue_failed
            .store(result.is_err(), Ordering::Release);
        result
    }

    /// 現在のglobal workspace状態を保存キューへ渡す。
    ///
    /// # Errors
    /// 共通workerが保存要求を受理できない場合にエラーを返す。
    pub fn enqueue_save(&self) -> anyhow::Result<()> {
        self.save()
    }

    /// このserviceが受理したworkspace保存の完了を待つ。
    ///
    /// # Errors
    /// 保存失敗またはworkerの待機失敗時にエラーを返す。
    pub fn flush_pending(&self) -> anyhow::Result<()> {
        self.save_queue.flush_for(&self.queue_prefix)
    }

    pub fn take_pending_save_error(&mut self) -> Option<String> {
        if self.reload_enqueue_error.is_some() {
            return self.reload_enqueue_error.take();
        }
        self.save_queue.take_error_for(&self.queue_prefix)
    }

    pub fn save_succeeded(&self) -> bool {
        !self.save_queue.has_pending_for(&self.queue_prefix)
            && !self.save_queue.has_error_for(&self.queue_prefix)
            && self.reload_enqueue_error.is_none()
            && !self.enqueue_failed.load(Ordering::Acquire)
    }

    pub fn reload_pending(&self) -> bool {
        self.reload_pending
    }

    pub fn persistence_pending(&self) -> bool {
        self.save_queue
            .check_pending_for(&self.queue_prefix)
            .unwrap_or(false)
            || self
                .save_queue
                .check_unreported_error_for(&self.queue_prefix)
                .unwrap_or(false)
            || (self.reload_pending
                && !self.save_queue.has_error_for(&self.queue_prefix)
                && !self.enqueue_failed.load(Ordering::Acquire))
    }

    pub fn is_ephemeral(&self) -> bool {
        self.ephemeral
    }
}

impl Drop for GlobalWorkspaceService {
    fn drop(&mut self) {
        let _ = self.save_queue.flush_for(&self.queue_prefix);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::repository::{GlobalWorkspaceRepository, InMemoryWorkspaceRepository};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    struct PanickingKey;

    impl Into<String> for PanickingKey {
        fn into(self) -> String {
            panic!("intentional key conversion panic");
        }
    }

    struct ControlledRepository {
        state: Mutex<GlobalWorkspaceState>,
        load_started: Sender<()>,
        load_gate: Mutex<Option<Receiver<()>>>,
        load_count: AtomicUsize,
        save_started: Sender<usize>,
        save_gate: Mutex<Option<Receiver<()>>>,
        save_count: AtomicUsize,
    }

    impl ControlledRepository {
        fn new(
            state: GlobalWorkspaceState,
            load_started: Sender<()>,
            load_gate: Receiver<()>,
            save_started: Sender<usize>,
            save_gate: Receiver<()>,
        ) -> Self {
            Self {
                state: Mutex::new(state),
                load_started,
                load_gate: Mutex::new(Some(load_gate)),
                load_count: AtomicUsize::new(0),
                save_started,
                save_gate: Mutex::new(Some(save_gate)),
                save_count: AtomicUsize::new(0),
            }
        }
    }

    impl GlobalWorkspaceRepository for ControlledRepository {
        fn load(&self) -> GlobalWorkspaceState {
            let count = self.load_count.fetch_add(1, Ordering::Relaxed);
            if count > 0
                && let Some(gate) = self.load_gate.lock().unwrap().take()
            {
                self.load_started.send(()).unwrap();
                gate.recv().unwrap();
            }
            self.state.lock().unwrap().clone()
        }

        fn save(&self, state: &GlobalWorkspaceState) -> anyhow::Result<()> {
            let count = self.save_count.fetch_add(1, Ordering::Relaxed);
            self.save_started.send(count).unwrap();
            if let Some(gate) = self.save_gate.lock().unwrap().take() {
                gate.recv().unwrap();
                if count == 0 {
                    return Err(anyhow::anyhow!("controlled save failure"));
                }
            }
            *self.state.lock().unwrap() = state.clone();
            Ok(())
        }
    }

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

        svc.reload();
        load_started_rx.recv().unwrap();
        let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({
            let worker = Arc::clone(&worker);
            move || worker.enqueue(PanickingKey, || Ok(()))
        }));
        assert!(panic_result.is_err());

        svc.poll_reload();
        assert!(!svc.reload_pending());
        assert!(!svc.persistence_pending());
        assert!(
            svc.take_pending_save_error()
                .is_some_and(|error| error.contains("save worker lock poisoned"))
        );

        load_gate_tx.send(()).unwrap();
    }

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

        svc.reload();
        load_started_rx.recv().unwrap();
        /* WHY: 読み込み中の再要求で古い結果を無効にする。 */
        svc.reload();
        load_gate_tx.send(()).unwrap();
        svc.flush_pending().unwrap();

        /* WHY: 古い結果を破棄して新しい読み込みを登録する。 */
        svc.poll_reload();
        assert!(svc.reload_pending());
        svc.flush_pending().unwrap();
        svc.poll_reload();

        assert_eq!(svc.state().persisted, vec!["/disk"]);
        assert!(!svc.reload_pending());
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
}
