use super::*;

struct BlockingSettingsRepository {
    started: mpsc::Sender<()>,
    release: Mutex<Option<mpsc::Receiver<()>>>,
}

impl katana_platform::SettingsRepository for BlockingSettingsRepository {
    fn load(&self) -> katana_platform::AppSettings {
        katana_platform::AppSettings::default()
    }

    fn save(&self, _settings: &katana_platform::AppSettings) -> anyhow::Result<()> {
        Ok(())
    }

    fn load_workspace_state(&self, _workspace_key: &str) -> Option<String> {
        None
    }

    fn save_workspace_state(&self, _workspace_key: &str, _state_json: &str) -> anyhow::Result<()> {
        self.started.send(()).unwrap();
        if let Some(release) = self.release.lock().unwrap().take() {
            release.recv().unwrap();
        }
        Ok(())
    }
}

#[test]
fn image_selection_does_not_wait_for_a_blocked_settings_save() {
    let _env_lock = HEADLESS_ENV_LOCK.lock().unwrap();
    let _headless = HeadlessEnvGuard::new();
    let dir = tempfile::tempdir().unwrap();
    let image_path = dir.path().join("blocked-save.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([40, 80, 120, 255]))
        .save(&image_path)
        .unwrap();

    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (select_tx, select_rx) = mpsc::channel();
    let (selected_tx, selected_rx) = mpsc::channel();
    let worker_path = image_path.clone();
    let app_thread = std::thread::spawn(move || {
        run_selection(worker_path, started_tx, release_rx, select_rx, selected_tx);
    });
    if started_rx.recv_timeout(Duration::from_secs(5)).is_err() {
        let _ = release_tx.send(());
        drop(select_tx);
        let _ = app_thread.join();
        panic!("blocked settings save did not start");
    }
    let select_sent = select_tx.send(());
    let selected = selected_rx.recv_timeout(Duration::from_secs(5));
    let _ = release_tx.send(());
    app_thread.join().unwrap();
    select_sent.unwrap();
    assert_eq!(selected.unwrap(), Some(image_path));
}

fn run_selection(
    worker_path: PathBuf,
    started_tx: mpsc::Sender<()>,
    release_rx: mpsc::Receiver<()>,
    select_rx: mpsc::Receiver<()>,
    selected_tx: mpsc::Sender<Option<PathBuf>>,
) {
    let mut app = blocked_app(started_tx, release_rx);
    let _ = app
        .state
        .config
        .settings
        .save_workspace_state("blocked", "{}");
    select_rx.recv().unwrap();
    app.handle_select_document(worker_path, true);
    selected_tx
        .send(
            app.state
                .active_document()
                .map(|document| document.path.clone()),
        )
        .unwrap();
}
fn blocked_app(started_tx: mpsc::Sender<()>, release_rx: mpsc::Receiver<()>) -> KatanaApp {
    let worker = Arc::new(katana_platform::SaveWorker::new(
        "test-ui-blocked-settings-save",
    ));
    let settings = katana_platform::SettingsService::with_save_worker(
        Box::new(BlockingSettingsRepository {
            started: started_tx,
            release: Mutex::new(Some(release_rx)),
        }),
        Arc::clone(&worker),
    );
    let global_workspace = katana_platform::workspace::GlobalWorkspaceService::with_save_worker(
        Box::new(katana_platform::workspace::InMemoryWorkspaceRepository::default()),
        Arc::clone(&worker),
    );
    let state = AppState::new_with_workspace(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        settings,
        Arc::new(katana_platform::InMemoryCacheService::default()),
        global_workspace,
    );
    KatanaApp::new(state)
}
