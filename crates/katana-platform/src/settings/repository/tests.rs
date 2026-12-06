use super::{JsonFileRepository, SettingsRepository};
use crate::settings::{AppSettings, SettingsDefaultOps};
use tempfile::TempDir;

#[test]
fn json_file_repository_loads_a_real_settings_file() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("settings.json");
    let repository = JsonFileRepository::new(path);
    let settings = AppSettings {
        language: "ja".to_string(),
        ..AppSettings::default()
    };

    repository.save(&settings).unwrap();

    assert_eq!(repository.load().language, "ja");
}

#[test]
fn json_file_repository_uses_defaults_when_file_is_not_found() {
    let temp_dir = TempDir::new().unwrap();
    let repository = JsonFileRepository::new(temp_dir.path().join("missing.json"));

    assert_eq!(
        repository.load().theme.theme,
        SettingsDefaultOps::default_theme()
    );
}

#[test]
fn json_file_repository_uses_defaults_for_invalid_json() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("invalid.json");
    std::fs::write(&path, "{not-json").unwrap();
    let repository = JsonFileRepository::new(path);

    assert_eq!(
        repository.load().theme.theme,
        SettingsDefaultOps::default_theme()
    );
}

#[test]
fn json_file_repository_uses_defaults_for_invalid_field_type() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("wrong-type.json");
    std::fs::write(&path, r#"{"language":42}"#).unwrap();
    let repository = JsonFileRepository::new(path);

    assert_eq!(
        repository.load().theme.theme,
        SettingsDefaultOps::default_theme()
    );
}

#[test]
fn json_file_repository_applies_migration_before_deserializing() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("old-settings.json");
    std::fs::write(
        &path,
        serde_json::json!({
            "version": "0.2.2",
            "linter": { "enabled": false }
        })
        .to_string(),
    )
    .unwrap();
    let repository = JsonFileRepository::new(path);

    let loaded = repository.load();
    assert_eq!(loaded.version, "0.2.3");
    assert!(!loaded.linter.enabled);
    let current = loaded.linter.preset_state.current.expect("migrated preset");
    assert_eq!(current.id, "katana");
    assert_eq!(current.label, "KatanA");
}

#[test]
fn json_file_repository_runs_full_migration_chain_in_order() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("legacy-settings.json");
    std::fs::write(&path, r#"{"version":"0.1.2","font_size":18.0}"#).unwrap();

    let loaded = JsonFileRepository::new(path).load();

    assert_eq!(loaded.version, "0.2.3");
    assert_eq!(loaded.font.size, 18.0);
}
