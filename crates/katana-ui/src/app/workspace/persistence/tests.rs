use super::*;
use crate::app_state::AppState;
use crate::shell::KatanaApp;
use katana_platform::{AppSettings, SettingsRepository, SettingsService};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
enum SaveEvent {
    Settings,
    Workspace(String),
}

struct RecordingRepository {
    events: Arc<Mutex<Vec<SaveEvent>>>,
}

impl SettingsRepository for RecordingRepository {
    fn load(&self) -> AppSettings {
        AppSettings::default()
    }

    fn save(&self, _settings: &AppSettings) -> anyhow::Result<()> {
        self.events.lock().unwrap().push(SaveEvent::Settings);
        Ok(())
    }

    fn load_workspace_state(&self, _workspace_key: &str) -> Option<String> {
        None
    }

    fn save_workspace_state(&self, workspace_key: &str, _state_json: &str) -> anyhow::Result<()> {
        self.events
            .lock()
            .unwrap()
            .push(SaveEvent::Workspace(workspace_key.to_string()));
        Ok(())
    }
}

fn app_with_recording_repository() -> (KatanaApp, Arc<Mutex<Vec<SaveEvent>>>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let settings = SettingsService::new(Box::new(RecordingRepository {
        events: Arc::clone(&events),
    }));
    let global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    let state = AppState::new_with_workspace(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        settings,
        Arc::new(katana_platform::InMemoryCacheService::default()),
        global_workspace,
    );
    let app = KatanaApp::new(state);
    app.state.config.settings.flush_pending().unwrap();
    events.lock().unwrap().clear();
    (app, events)
}

fn workspace(root: PathBuf) -> katana_core::workspace::Workspace {
    katana_core::workspace::Workspace::new(root, Vec::new())
}

fn recorded_events(events: &Arc<Mutex<Vec<SaveEvent>>>) -> Vec<SaveEvent> {
    events.lock().unwrap().to_vec()
}

#[test]
fn no_workspace_queues_settings_without_workspace_state() {
    let (mut app, events) = app_with_recording_repository();

    super::save_workspace_state(&mut app);
    app.state.config.settings.flush_pending().unwrap();

    assert_eq!(recorded_events(&events), vec![SaveEvent::Settings]);
}

#[test]
fn temporary_workspace_queues_settings_without_workspace_state() {
    let (mut app, events) = app_with_recording_repository();
    let root = PathBuf::from("katana-temporary-workspace");
    app.state.workspace.data = Some(workspace(root.clone()));
    app.state.workspace.temporary_roots.insert(root);

    super::save_workspace_state(&mut app);
    app.state.config.settings.flush_pending().unwrap();

    assert_eq!(recorded_events(&events), vec![SaveEvent::Settings]);
}

#[test]
fn normal_workspace_queues_settings_before_workspace_state() {
    let (mut app, events) = app_with_recording_repository();
    app.state.workspace.data = Some(workspace(PathBuf::from("katana-normal-workspace")));

    super::save_workspace_state(&mut app);
    app.state.config.settings.flush_pending().unwrap();

    let events = recorded_events(&events);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0], SaveEvent::Settings);
    assert!(matches!(events[1], SaveEvent::Workspace(_)));
}
