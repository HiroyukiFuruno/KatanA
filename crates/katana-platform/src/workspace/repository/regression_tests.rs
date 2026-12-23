use super::{GlobalWorkspaceRepository, GlobalWorkspaceState, JsonWorkspaceRepository};
use katana_core::system::ProcessService;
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

fn run_with_isolated_logging(name: &str) -> bool {
    const CHILD: &str = "KATANA_WORKSPACE_LOG_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    /* WHY: 同じログ出力箇所を購読なしのテストが先に使うと、プロセス共有の
    tracing の判定で記録を取り逃がす。購読とファイル読み込みを一緒に隔離する。 */
    let module = module_path!()
        .strip_prefix("katana_platform::")
        .expect("test module");
    let executable = std::env::current_exe().expect("test executable");
    let output = ProcessService::create_command(executable.to_str().expect("UTF-8 executable"))
        .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("isolated workspace test");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "stdout={stdout} stderr={stderr}"
    );
    true
}

#[test]
fn regression_invalid_workspace_json_returns_default_state() {
    if run_with_isolated_logging("regression_invalid_workspace_json_returns_default_state") {
        return;
    }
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
    if run_with_isolated_logging("regression_missing_workspace_file_returns_default_state") {
        return;
    }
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
