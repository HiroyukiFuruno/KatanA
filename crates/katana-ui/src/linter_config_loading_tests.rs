#[test]
fn target_config_path_uses_global_or_workspace_config() {
    let mut state = make_state();
    let global_path = MarkdownLinterConfigOps::target_config_path(&state);
    assert_eq!(
        global_path,
        MarkdownLinterConfigOps::resolve_global_config_path(
            std::env::var_os("KATANA_CONFIG_DIR"),
            dirs::config_dir(),
        )
    );

    let dir = tempfile::tempdir().expect("tempdir must be available");
    state
        .config
        .settings
        .settings_mut()
        .linter
        .use_workspace_local_config = true;
    state.workspace.data = Some(Workspace::new(dir.path(), Vec::new()));
    assert_eq!(
        MarkdownLinterConfigOps::target_config_path(&state),
        dir.path().join(".markdownlint.json")
    );
}

#[test]
fn global_config_path_stays_inside_configured_profile() {
    let path = MarkdownLinterConfigOps::resolve_global_config_path(
        Some(OsString::from("/tmp/katana-isolated")),
        Some(PathBuf::from("/Users/test/Library/Application Support")),
    );

    assert_eq!(
        path,
        PathBuf::from("/tmp/katana-isolated/.markdownlint.json")
    );
}

#[test]
fn global_config_path_falls_back_for_missing_or_empty_profile() {
    let platform_config_dir = Some(PathBuf::from("/fixed/config"));
    let expected = PathBuf::from("/fixed/config/KatanA/.markdownlint.json");

    assert_eq!(
        MarkdownLinterConfigOps::resolve_global_config_path(None, platform_config_dir.clone()),
        expected
    );
    assert_eq!(
        MarkdownLinterConfigOps::resolve_global_config_path(
            Some(OsString::new()),
            platform_config_dir,
        ),
        expected
    );
}

#[test]
fn target_config_path_uses_workspace_jsonc_when_present() {
    let dir = tempfile::tempdir().expect("tempdir must be available");
    std::fs::write(
        dir.path().join(".markdownlint.jsonc"),
        "{\n  \"default\": false\n}\n",
    )
    .expect("workspace jsonc must be writable");
    let state = make_workspace_state(&dir);

    assert_eq!(
        MarkdownLinterConfigOps::target_config_path(&state),
        dir.path().join(".markdownlint.jsonc")
    );
}

#[test]
fn load_options_uses_kml_config_conversion() {
    let dir = tempfile::tempdir().expect("tempdir must be available");
    std::fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"default": false, "MD001": true}"#,
    )
    .expect("workspace json must be writable");
    let state = make_workspace_state(&dir);

    let options = MarkdownLinterConfigOps::load_options(&state);

    assert!(
        options
            .rules
            .get("MD001")
            .expect("MD001 must exist")
            .enabled
    );
    assert!(options.rules.values().any(|rule| !rule.enabled));
}

#[test]
fn regression_linter_config_uses_relative_path_without_a_profile() {
    assert_eq!(
        MarkdownLinterConfigOps::resolve_global_config_path(Some(OsString::new()), None),
        PathBuf::from(".").join("KatanA").join(".markdownlint.json"),
    );
}
