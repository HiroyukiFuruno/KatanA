use super::types::{SaveTask, SaveWorker};

impl SaveWorker {
    /// Enqueues or replaces pending work for a save-source key.
    ///
    /// # Errors
    /// Returns an error when the worker is stopped or its state lock is poisoned.
    pub fn enqueue<F>(&self, key: impl Into<String>, task: F) -> anyhow::Result<()>
    where
        F: FnOnce() -> anyhow::Result<()> + Send + 'static,
    {
        let (lock, wake) = &*self.state;
        let mut state = lock
            .lock()
            .map_err(|_| anyhow::anyhow!("save worker lock poisoned"))?;
        if state.stopping {
            return Err(anyhow::anyhow!("save worker stopped"));
        }
        let key = key.into();
        if state.pending.contains_key(&key) {
            state.order.retain(|pending| pending != &key);
        }
        state.order.push_back(key.clone());
        state.pending.insert(key, Box::new(task) as SaveTask);
        wake.notify_one();
        Ok(())
    }

    /// Waits for all accepted work and returns retained task failures.
    ///
    /// # Errors
    /// Returns an error when the worker state cannot be locked or a task failed.
    pub fn flush(&self) -> anyhow::Result<()> {
        let (lock, wake) = &*self.state;
        let mut state = lock
            .lock()
            .map_err(|_| anyhow::anyhow!("save worker lock poisoned"))?;
        while !state.pending.is_empty() || state.running {
            state = wake
                .wait(state)
                .map_err(|_| anyhow::anyhow!("save worker wait poisoned"))?;
        }
        if state.error.is_empty() {
            Ok(())
        } else {
            let errors = state
                .error
                .iter()
                .map(|(key, error)| format!("{key}: {error}"))
                .collect::<Vec<_>>()
                .join("; ");
            Err(anyhow::anyhow!(errors))
        }
    }

    /// Waits for accepted work belonging to a save-source prefix.
    ///
    /// # Errors
    /// Returns an error when the worker state cannot be locked or a task failed.
    pub fn flush_for(&self, prefix: &str) -> anyhow::Result<()> {
        let (lock, wake) = &*self.state;
        let mut state = lock
            .lock()
            .map_err(|_| anyhow::anyhow!("save worker lock poisoned"))?;
        while state.pending.keys().any(|key| key.starts_with(prefix))
            || state.running_keys.iter().any(|key| key.starts_with(prefix))
        {
            state = wake
                .wait(state)
                .map_err(|_| anyhow::anyhow!("save worker wait poisoned"))?;
        }
        let errors = state
            .error
            .iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, error)| format!("{key}: {error}"))
            .collect::<Vec<_>>();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(anyhow::anyhow!(errors.join("; ")))
        }
    }
}
