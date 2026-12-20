use super::SettingsService;
use std::sync::Arc;
use std::sync::atomic::Ordering;

impl SettingsService {
    /// # Errors
    /// 保存要求をworkerが受理できない場合にエラーを返す。
    pub fn save(&self) -> anyhow::Result<()> {
        let repository = Arc::clone(&self.repository);
        let settings = self.settings.clone();
        let failed = Arc::clone(&self.settings_enqueue_failed);
        let generation = self
            .settings_enqueue_generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        let result = self
            .save_queue
            .enqueue(format!("{}settings", self.queue_prefix), move || {
                let result = repository.save(&settings);
                if result.is_ok()
                    && let Ok(mut state) = failed.lock()
                    && state.is_some_and(|value| value <= generation)
                {
                    *state = None;
                }
                result
            });
        if result.is_err()
            && let Ok(mut state) = self.settings_enqueue_failed.lock()
        {
            *state = Some(generation);
        }
        result
    }

    pub fn load_workspace_state(&self, key: &str) -> Option<String> {
        if let Some(value) = self.workspace_cache.lock().ok()?.get(key).cloned() {
            return Some(value);
        }
        self.repository.load_workspace_state(key)
    }

    /// # Errors
    /// 保存要求をworkerが受理できない場合、またはrepositoryの保存に失敗した場合にエラーを返す。
    pub fn save_workspace_state(&self, key: &str, state: &str) -> anyhow::Result<()> {
        let key = key.to_string();
        let state = state.to_string();
        let generation = self
            .workspace_enqueue_generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        let result = self.enqueue_workspace_save(&key, &state, generation);
        if result.is_ok()
            && let Ok(mut cache) = self.workspace_cache.lock()
        {
            cache.insert(key.clone(), state);
        }
        if result.is_err()
            && let Ok(mut map) = self.workspace_enqueue_failed.lock()
        {
            map.insert(key, generation);
        }
        result
    }

    fn enqueue_workspace_save(
        &self,
        key: &str,
        state: &str,
        generation: u64,
    ) -> anyhow::Result<()> {
        let repository = Arc::clone(&self.repository);
        let failed = Arc::clone(&self.workspace_enqueue_failed);
        let queued_key = key.to_string();
        let queued_state = state.to_string();
        self.save_queue
            .enqueue(format!("{}workspace:{key}", self.queue_prefix), move || {
                let result = repository.save_workspace_state(&queued_key, &queued_state);
                if result.is_ok()
                    && let Ok(mut map) = failed.lock()
                    && map
                        .get(&queued_key)
                        .is_some_and(|value| *value <= generation)
                {
                    map.remove(&queued_key);
                }
                result
            })
    }

    /// # Errors
    /// 保存要求をworkerが受理できない場合、またはworkspace keyと状態の指定が不一致の場合にエラーを返す。
    pub fn enqueue_save_workspace_state(
        &self,
        key: Option<&str>,
        state: Option<&str>,
    ) -> anyhow::Result<()> {
        let workspace = match (key, state) {
            (Some(key), Some(state)) => Some((key, state)),
            (None, None) => None,
            _ => {
                return Err(anyhow::anyhow!(
                    "workspace key and state must be provided together"
                ));
            }
        };
        self.save()?;
        if let Some((key, state)) = workspace {
            self.save_workspace_state(key, state)?;
        }
        Ok(())
    }

    /// # Errors
    /// 保存処理が失敗した場合、またはworkerの待機に失敗した場合にエラーを返す。
    pub fn flush_pending(&self) -> anyhow::Result<()> {
        self.save_queue.flush_for(&self.queue_prefix)
    }
    pub fn take_pending_save_error(&self) -> Option<String> {
        self.save_queue.take_error_for(&self.queue_prefix)
    }
    pub fn take_pending_settings_error(&self) -> Option<String> {
        self.save_queue
            .take_error_for(&format!("{}settings", self.queue_prefix))
    }
    pub fn take_pending_workspace_error(&self) -> Option<String> {
        self.save_queue
            .take_error_for(&format!("{}workspace:", self.queue_prefix))
    }
    pub fn settings_save_succeeded(&self) -> bool {
        self.settings_enqueue_failed
            .lock()
            .map(|state| state.is_none())
            .unwrap_or(false)
            && !self
                .save_queue
                .has_pending_for(&format!("{}settings", self.queue_prefix))
            && !self
                .save_queue
                .has_error_for(&format!("{}settings", self.queue_prefix))
    }
    pub fn workspace_save_succeeded(&self) -> bool {
        self.workspace_enqueue_failed
            .lock()
            .map(|state| state.is_empty())
            .unwrap_or(false)
            && !self
                .save_queue
                .has_pending_for(&format!("{}workspace:", self.queue_prefix))
            && !self
                .save_queue
                .has_error_for(&format!("{}workspace:", self.queue_prefix))
    }
    pub fn save_pending(&self) -> bool {
        self.save_queue.has_pending_for(&self.queue_prefix)
            || self.save_queue.has_unreported_error_for(&self.queue_prefix)
    }

    #[cfg(test)]
    pub(crate) fn mark_settings_enqueue_failed_for_test(&self) {
        let generation = self
            .settings_enqueue_generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        *self.settings_enqueue_failed.lock().unwrap() = Some(generation);
    }
    #[cfg(test)]
    pub(crate) fn mark_workspace_enqueue_failed_for_test(&self, key: &str) {
        let generation = self
            .workspace_enqueue_generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        self.workspace_enqueue_failed
            .lock()
            .unwrap()
            .insert(key.to_string(), generation);
    }
}
