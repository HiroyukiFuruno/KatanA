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
mod tests;
