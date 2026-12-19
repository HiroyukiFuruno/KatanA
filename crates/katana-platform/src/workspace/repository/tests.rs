use super::*;
use tempfile::tempdir;

#[test]
fn test_json_repository_migration_v0_2_0() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let workspace_path = dir.path().join("workspace.json");

    /* WHY: Create a legacy settings.json matching the v0.2.0 structure */
    let legacy_json = serde_json::json!({
        "workspace": {
            "persisted": ["/path/a", "/path/b"],
            "histories": ["/path/a", "/path/c"]
        }
    });
    std::fs::write(&settings_path, legacy_json.to_string()).unwrap();

    let repo = JsonWorkspaceRepository::new(workspace_path);
    let state = repo.load();

    assert_eq!(state.persisted, vec!["/path/a", "/path/b"]);
    assert_eq!(state.histories, vec!["/path/a", "/path/c"]);
}

#[test]
fn test_json_repository_save_and_load() {
    let dir = tempdir().unwrap();
    /* WHY: Test parent creation */
    let path = dir.path().join("subdir/workspace.json");
    let repo = JsonWorkspaceRepository::new(path.clone());

    let state = GlobalWorkspaceState {
        persisted: vec!["/test/p1".to_string()],
        histories: vec!["/test/h1".to_string()],
        ..GlobalWorkspaceState::default()
    };

    repo.save(&state).unwrap();
    assert!(path.exists());

    let loaded = repo.load();
    assert_eq!(loaded.persisted, state.persisted);
    assert_eq!(loaded.histories, state.histories);
}

#[test]
fn workspace_json_preserves_open_workspace_tabs() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("workspace.json");
    let repo = JsonWorkspaceRepository::new(path);

    let state = GlobalWorkspaceState {
        persisted: vec!["/work/a".to_string(), "/work/b".to_string()],
        histories: vec!["/work/b".to_string()],
        open_workspace_tabs: vec!["/work/a".to_string(), "/work/b".to_string()],
        active_workspace: Some("/work/b".to_string()),
    };

    repo.save(&state).unwrap();
    let loaded = repo.load();

    assert_eq!(loaded.open_workspace_tabs, state.open_workspace_tabs);
    assert_eq!(loaded.active_workspace, state.active_workspace);
}

#[test]
fn test_json_repository_invalid_json() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("invalid.json");
    std::fs::write(&path, "not a json").unwrap();

    let repo = JsonWorkspaceRepository::new(path);
    let state = repo.load();
    /* WHY: Should return default state on deserialization error */
    assert!(state.persisted.is_empty());
    assert!(state.histories.is_empty());
}

#[test]
fn test_json_repository_migration_no_data() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let workspace_path = dir.path().join("workspace.json");

    /* WHY: Create a settings.json WITHOUT workspace entry */
    let legacy_json = serde_json::json!({
        "other": "data"
    });
    std::fs::write(&settings_path, legacy_json.to_string()).unwrap();

    let repo = JsonWorkspaceRepository::new(workspace_path);
    let state = repo.load();
    assert!(state.persisted.is_empty());
}

#[test]
fn test_json_repository_migration_partial_data() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let workspace_path = dir.path().join("workspace.json");

    /* WHY: Create a settings.json WITH ONLY persisted search */
    let legacy_json = serde_json::json!({
        "workspace": {
            "persisted": ["/only/one"]
        }
    });
    std::fs::write(&settings_path, legacy_json.to_string()).unwrap();

    let repo = JsonWorkspaceRepository::new(workspace_path);
    let state = repo.load();
    assert_eq!(state.persisted, vec!["/only/one"]);
    assert!(state.histories.is_empty());
}

#[test]
fn test_json_repository_migration_empty_workspace_json_triggers_migration() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let workspace_path = dir.path().join("workspace.json");

    /* WHY: Create a legacy settings.json */
    let legacy_json = serde_json::json!({
        "workspace": { "persisted": ["/migrated"] }
    });
    std::fs::write(&settings_path, legacy_json.to_string()).unwrap();

    /* WHY: Create a valid but EMPTY workspace.json */
    let empty_state = GlobalWorkspaceState::default();
    std::fs::write(
        &workspace_path,
        serde_json::to_string(&empty_state).unwrap(),
    )
    .unwrap();

    let repo = JsonWorkspaceRepository::new(workspace_path);
    let state = repo.load();
    /* WHY: It should have triggered migration because the file existed but was empty */
    assert_eq!(state.persisted, vec!["/migrated"]);
}

#[test]
fn test_json_repository_migration_returns_none_when_no_data_found() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let workspace_path = dir.path().join("workspace.json");

    /* WHY: Create a settings.json with workspace object but NO targeted fields */
    let legacy_json = serde_json::json!({
        "workspace": { "other": "junk" }
    });
    std::fs::write(&settings_path, legacy_json.to_string()).unwrap();

    let repo = JsonWorkspaceRepository::new(workspace_path);
    /* WHY: Direct call to check line 109 coverage branch */
    let migrated = repo.try_migrate_v0_2_0();
    assert!(migrated.is_none());
}

#[test]
fn test_in_memory_repository_ephemeral() {
    let repo = InMemoryWorkspaceRepository::default();
    assert!(repo.is_ephemeral());
}

#[test]
fn test_json_repository_not_ephemeral() {
    let repo = JsonWorkspaceRepository::new(PathBuf::from("dummy"));
    assert!(!repo.is_ephemeral());
}
