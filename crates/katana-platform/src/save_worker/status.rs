use super::types::SaveWorker;

impl SaveWorker {
    pub(crate) fn check_pending_for(&self, prefix: &str) -> anyhow::Result<bool> {
        let (lock, _) = &*self.state;
        let state = lock
            .lock()
            .map_err(|_| anyhow::anyhow!("save worker lock poisoned"))?;
        Ok(state.pending.iter().any(|(key, _)| key.starts_with(prefix))
            || state.running_keys.iter().any(|key| key.starts_with(prefix)))
    }

    pub fn has_pending_for(&self, prefix: &str) -> bool {
        self.check_pending_for(prefix).unwrap_or(true)
    }

    pub fn take_error(&self) -> Option<String> {
        self.take_error_for("")
    }

    pub fn take_error_for(&self, prefix: &str) -> Option<String> {
        let (lock, _) = &*self.state;
        let mut state = lock.lock().ok()?;
        let keys = state
            .error
            .keys()
            .filter(|key| key.starts_with(prefix) && !state.notified_errors.contains(*key))
            .cloned()
            .collect::<Vec<_>>();
        if keys.is_empty() {
            None
        } else {
            let errors = keys
                .iter()
                .filter_map(|key| state.error.get(key).map(|error| format!("{key}: {error}")))
                .collect::<Vec<_>>();
            state.notified_errors.extend(keys);
            Some(errors.join("; "))
        }
    }

    pub fn has_error_for(&self, prefix: &str) -> bool {
        let (lock, _) = &*self.state;
        lock.lock()
            .map(|state| state.error.keys().any(|key| key.starts_with(prefix)))
            .unwrap_or(true)
    }

    pub fn has_unreported_error_for(&self, prefix: &str) -> bool {
        self.check_unreported_error_for(prefix).unwrap_or(true)
    }

    pub(crate) fn check_unreported_error_for(&self, prefix: &str) -> anyhow::Result<bool> {
        let (lock, _) = &*self.state;
        let state = lock
            .lock()
            .map_err(|_| anyhow::anyhow!("save worker lock poisoned"))?;
        Ok(state
            .error
            .keys()
            .any(|key| key.starts_with(prefix) && !state.notified_errors.contains(key)))
    }
}
