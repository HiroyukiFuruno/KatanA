use super::linter_options_bridge::MarkdownLinterOptionsBridgeOps;
use katana_core::workspace::Workspace;
use katana_platform::settings::types::RuleSeverity;
use std::sync::Arc;

fn make_state(dir: &tempfile::TempDir) -> crate::app_state::AppState {
    let mut state = crate::app_state::AppState::new(
        Default::default(),
        Default::default(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state
        .config
        .settings
        .settings_mut()
        .linter
        .use_workspace_local_config = true;
    state.workspace.data = Some(Workspace::new(dir.path(), Vec::new()));
    state
}

#[test]
fn katana_ignore_disables_rule_in_effective_options() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".markdownlint.json"), r#"{"MD001": true}"#).unwrap();
    let mut state = make_state(&dir);
    state
        .config
        .settings
        .settings_mut()
        .linter
        .rule_severity
        .insert("MD001".to_string(), RuleSeverity::Ignore);

    let options =
        MarkdownLinterOptionsBridgeOps::load_effective_options(&state, &dir.path().join("doc.md"));

    assert!(!options.rules.get("MD001").unwrap().enabled);
}

#[test]
fn katana_warning_does_not_reenable_disabled_markdownlint_rule() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"default": false, "MD001": false}"#,
    )
    .unwrap();
    let mut state = make_state(&dir);
    state
        .config
        .settings
        .settings_mut()
        .linter
        .rule_severity
        .insert("MD001".to_string(), RuleSeverity::Warning);

    let options =
        MarkdownLinterOptionsBridgeOps::load_effective_options(&state, &dir.path().join("doc.md"));

    assert!(!options.rules.get("MD001").unwrap().enabled);
}

#[test]
fn katana_ignore_keeps_rule_properties_for_restore() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"MD013": {"enabled": true, "line_length": 80}}"#,
    )
    .unwrap();
    let mut state = make_state(&dir);
    let path = dir.path().join("doc.md");
    set_line_severity(&mut state, RuleSeverity::Ignore);
    let ignored_options = MarkdownLinterOptionsBridgeOps::load_effective_options(&state, &path);
    let rule = ignored_options.rules.get("MD013").unwrap();
    assert!(!rule.enabled);
    assert_eq!(rule.properties.get("line_length"), Some(&"80".to_string()));
    set_line_severity(&mut state, RuleSeverity::Warning);
    let restored_options = MarkdownLinterOptionsBridgeOps::load_effective_options(&state, &path);
    assert!(restored_options.rules.get("MD013").unwrap().enabled);
}

fn set_line_severity(state: &mut crate::app_state::AppState, severity: RuleSeverity) {
    state
        .config
        .settings
        .settings_mut()
        .linter
        .rule_severity
        .insert("MD013".to_string(), severity);
}
mod line_length_tests;
