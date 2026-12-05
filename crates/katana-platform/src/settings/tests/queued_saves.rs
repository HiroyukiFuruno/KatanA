use super::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

struct RepositoryState {
    settings: AppSettings,
    workspace_states: HashMap<String, String>,
}

struct QueueTestRepository {
    state: Arc<Mutex<RepositoryState>>,
    slow_started: Option<mpsc::Sender<()>>,
    slow_release: Option<Arc<Mutex<Option<mpsc::Receiver<()>>>>>,
}

impl QueueTestRepository {
    fn new(initial: &[(&str, &str)]) -> (Self, Arc<Mutex<RepositoryState>>) {
        let workspace_states = initial
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect();
        let state = Arc::new(Mutex::new(RepositoryState {
            settings: AppSettings::default(),
            workspace_states,
        }));
        (
            Self {
                state: Arc::clone(&state),
                slow_started: None,
                slow_release: None,
            },
            state,
        )
    }

    fn blocking(
        initial: &[(&str, &str)],
    ) -> (
        Self,
        Arc<Mutex<RepositoryState>>,
        mpsc::Receiver<()>,
        mpsc::Sender<()>,
    ) {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (mut repository, state) = Self::new(initial);
        repository.slow_started = Some(started_tx);
        repository.slow_release = Some(Arc::new(Mutex::new(Some(release_rx))));
        (repository, state, started_rx, release_tx)
    }
}

impl SettingsRepository for QueueTestRepository {
    fn load(&self) -> AppSettings {
        self.state.lock().unwrap().settings.clone()
    }

    fn save(&self, settings: &AppSettings) -> anyhow::Result<()> {
        self.state.lock().unwrap().settings = settings.clone();
        Ok(())
    }

    fn load_workspace_state(&self, key: &str) -> Option<String> {
        self.state
            .lock()
            .unwrap()
            .workspace_states
            .get(key)
            .cloned()
    }

    fn save_workspace_state(&self, key: &str, value: &str) -> anyhow::Result<()> {
        if key == "slow"
            && let Some(started) = &self.slow_started
        {
            started.send(()).unwrap();
            if let Some(release) = self
                .slow_release
                .as_ref()
                .and_then(|r| r.lock().unwrap().take())
            {
                release.recv().unwrap();
            }
        }
        self.state
            .lock()
            .unwrap()
            .workspace_states
            .insert(key.to_string(), value.to_string());
        Ok(())
    }
}

#[test]
fn reads_another_workspace_while_a_save_is_slow() {
    let (repository, _state, started, release) =
        QueueTestRepository::blocking(&[("other", "existing")]);
    let service = Arc::new(SettingsService::new(Box::new(repository)));
    service.save_workspace_state("slow", "new").unwrap();
    started.recv_timeout(Duration::from_secs(1)).unwrap();

    let (loaded_tx, loaded_rx) = mpsc::channel();
    let reader = Arc::clone(&service);
    std::thread::spawn(move || {
        let _ = loaded_tx.send(reader.load_workspace_state("other"));
    });
    let loaded = loaded_rx.recv_timeout(Duration::from_secs(1));
    release.send(()).unwrap();
    assert_eq!(loaded.unwrap().as_deref(), Some("existing"));
    service.flush_pending().unwrap();
}

#[test]
fn flush_persists_latest_value_per_workspace_without_dropping_other_keys() {
    let (repository, state, started, release) = QueueTestRepository::blocking(&[]);
    let service = SettingsService::new(Box::new(repository));
    service.save_workspace_state("slow", "barrier").unwrap();
    started.recv_timeout(Duration::from_secs(1)).unwrap();
    service.save_workspace_state("same", "old").unwrap();
    service.save_workspace_state("same", "latest").unwrap();
    service.save_workspace_state("other", "kept").unwrap();
    release.send(()).unwrap();
    service.flush_pending().unwrap();

    let saved = &state.lock().unwrap().workspace_states;
    assert_eq!(saved.get("same").map(String::as_str), Some("latest"));
    assert_eq!(saved.get("other").map(String::as_str), Some("kept"));
}

#[test]
fn separate_services_do_not_coalesce_the_same_workspace_key() {
    let (repo_a, state_a) = QueueTestRepository::new(&[]);
    let (repo_b, state_b) = QueueTestRepository::new(&[]);
    let worker = Arc::new(crate::save_worker::SaveWorker::new(
        "test-settings-shared-worker",
    ));
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    worker
        .enqueue("barrier", move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(())
        })
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();

    let service_a = SettingsService::with_save_worker(Box::new(repo_a), Arc::clone(&worker));
    let service_b = SettingsService::with_save_worker(Box::new(repo_b), Arc::clone(&worker));
    service_a.save_workspace_state("same", "from-a").unwrap();
    service_b.save_workspace_state("same", "from-b").unwrap();
    release_tx.send(()).unwrap();
    worker.flush().unwrap();

    assert_eq!(state_a.lock().unwrap().workspace_states["same"], "from-a");
    assert_eq!(state_b.lock().unwrap().workspace_states["same"], "from-b");
}
