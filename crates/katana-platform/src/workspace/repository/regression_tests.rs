use super::{GlobalWorkspaceRepository, GlobalWorkspaceState, JsonWorkspaceRepository};
use std::io::{Result as IoResult, Write};
use std::sync::{Arc, Mutex};
use tracing::Level;

#[derive(Clone)]
struct SharedWriter(Arc<Mutex<Vec<u8>>>);

impl Write for SharedWriter {
    fn write(&mut self, bytes: &[u8]) -> IoResult<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> IoResult<()> {
        Ok(())
    }
}

fn load_with_logs(repo: &JsonWorkspaceRepository, level: Level) -> (GlobalWorkspaceState, String) {
    let output = Arc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(level)
        .with_writer({
            let output = Arc::clone(&output);
            move || SharedWriter(Arc::clone(&output))
        })
        .finish();
    let state = tracing::subscriber::with_default(subscriber, || repo.load());
    let logs = String::from_utf8(output.lock().unwrap().clone()).unwrap();
    (state, logs)
}

#[test]
fn regression_invalid_workspace_json_returns_default_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("workspace.json");
    std::fs::write(&path, "{invalid json").unwrap();

    let repo = JsonWorkspaceRepository::new(path.clone());
    let (state, logs) = load_with_logs(&repo, Level::ERROR);

    assert!(state.persisted.is_empty());
    assert!(state.histories.is_empty());
    assert!(state.open_workspace_tabs.is_empty());
    assert!(state.active_workspace.is_none());
    assert!(logs.contains("ERROR"));
    assert!(logs.contains("Failed to deserialize workspace state"));
    assert!(logs.contains(&format!("{path:?}")));
}

#[test]
fn regression_missing_workspace_file_returns_default_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-workspace.json");

    let repo = JsonWorkspaceRepository::new(path.clone());
    let (state, logs) = load_with_logs(&repo, Level::DEBUG);

    assert!(state.persisted.is_empty());
    assert!(state.histories.is_empty());
    assert!(state.open_workspace_tabs.is_empty());
    assert!(state.active_workspace.is_none());
    assert!(logs.contains("DEBUG"));
    assert!(logs.contains("Failed to read workspace state"));
    assert!(logs.contains(&format!("{path:?}")));
}
