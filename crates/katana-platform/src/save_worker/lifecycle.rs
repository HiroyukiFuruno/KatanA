use super::types::{SaveWorker, State};
use std::sync::{Arc, Condvar, Mutex};

impl SaveWorker {
    pub fn new(name: &str) -> Self {
        let state = Arc::new((
            Mutex::new(State {
                pending: std::collections::VecDeque::new(),
                running: false,
                running_keys: Vec::new(),
                stopping: false,
                error: std::collections::HashMap::new(),
                notified_errors: std::collections::HashSet::new(),
            }),
            Condvar::new(),
        ));
        let worker_state = Arc::clone(&state);
        let thread = std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || {
                loop {
                    let (key, task) = {
                        let (lock, wake) = &*worker_state;
                        let Ok(mut state) = lock.lock() else { return };
                        while state.pending.is_empty() && !state.stopping {
                            let Ok(next_state) = wake.wait(state) else {
                                return;
                            };
                            state = next_state;
                        }
                        if state.pending.is_empty() && state.stopping {
                            return;
                        }
                        let Some((key, task)) = state.pending.pop_front() else {
                            continue;
                        };
                        state.running = true;
                        state.running_keys = vec![key.clone()];
                        (key, task)
                    };
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task))
                        .unwrap_or_else(|_| Err(anyhow::anyhow!("queued operation panicked")));
                    let (lock, wake) = &*worker_state;
                    let Ok(mut state) = lock.lock() else { return };
                    match result {
                        Ok(()) => {
                            state.error.remove(&key);
                            state.notified_errors.remove(&key);
                        }
                        Err(error) => {
                            state.notified_errors.remove(&key);
                            state.error.insert(key, error.to_string());
                        }
                    }
                    state.running = false;
                    state.running_keys.clear();
                    wake.notify_all();
                }
            })
            .unwrap_or_else(|error| panic!("failed to start save worker: {error}"));
        Self {
            state,
            thread: Some(thread),
        }
    }
}

impl Drop for SaveWorker {
    fn drop(&mut self) {
        let (lock, wake) = &*self.state;
        let mut state = match lock.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.stopping = true;
        wake.notify_all();
        drop(state);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
