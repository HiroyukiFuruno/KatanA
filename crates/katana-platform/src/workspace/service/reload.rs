use super::GlobalWorkspaceService;
use crate::workspace::types::GlobalWorkspaceState;
use std::sync::{Arc, Mutex};

impl GlobalWorkspaceService {
    pub fn reload(&mut self) {
        self.reload_generation = self.reload_generation.wrapping_add(1);
        self.reload_pending = true;
        self.schedule_reload_if_ready();
    }

    pub fn poll_reload(&mut self) {
        if !self.reload_pending {
            return;
        }

        if let Some((generation, result)) = self.pending_reload.take() {
            match self.save_queue.check_pending_for(&self.queue_prefix) {
                Ok(true) => {
                    self.pending_reload = Some((generation, result));
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    self.handle_reload_failure(error);
                    return;
                }
            }
            let loaded = result.lock().ok().and_then(|mut result| result.take());
            if self.is_reload_current(generation)
                && let Some(loaded) = loaded
            {
                self.state = loaded;
                self.reload_enqueue_error.take();
                self.reload_pending = false;
                return;
            }
        }

        self.schedule_reload_if_ready();
    }

    fn is_reload_current(&self, generation: u64) -> bool {
        generation == self.reload_generation
            && !self.save_queue.has_error_for(&self.queue_prefix)
            && !self
                .enqueue_failed
                .load(std::sync::atomic::Ordering::Acquire)
    }

    fn schedule_reload_if_ready(&mut self) {
        if let Err(error) = self.try_schedule_reload() {
            self.handle_reload_failure(error);
        }
    }

    fn try_schedule_reload(&mut self) -> anyhow::Result<()> {
        let has_pending = self.save_queue.check_pending_for(&self.queue_prefix)?;
        if self.pending_reload.is_some()
            || has_pending
            || self.save_queue.has_error_for(&self.queue_prefix)
            || self
                .enqueue_failed
                .load(std::sync::atomic::Ordering::Acquire)
        {
            return Ok(());
        }

        let generation = self.reload_generation;
        let result = Arc::new(Mutex::new(None::<GlobalWorkspaceState>));
        let result_for_task = Arc::clone(&result);
        let repository = Arc::clone(&self.repository);
        let key = format!("{}reload", self.queue_prefix);
        self.save_queue.enqueue(key, move || {
            let state = repository.load();
            result_for_task
                .lock()
                .map_err(|_| anyhow::anyhow!("reload result lock poisoned"))?
                .replace(state);
            Ok(())
        })?;
        self.pending_reload = Some((generation, result));
        Ok(())
    }

    fn handle_reload_failure(&mut self, error: anyhow::Error) {
        self.reload_enqueue_error = Some(error.to_string());
        self.pending_reload = None;
        self.reload_pending = false;
        tracing::warn!("Failed to queue workspace reload: {error}");
    }
}
