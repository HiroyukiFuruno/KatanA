fn build_settings_json(settings: &FixtureSettings, workspace_dir: Option<&Path>) -> String {
    let app_version = katana_ui::about_info::APP_VERSION;
    let theme_str = settings.theme.as_deref().unwrap_or("dark");
    let locale = settings.locale.as_deref().unwrap_or("en");
    let preset = settings.preset.as_deref().unwrap_or_else(|| {
        if theme_str == "light" {
            "KatanaLight"
        } else {
            "KatanaDark"
        }
    });
    let explorer_visible = settings.explorer_visible.unwrap_or(false);
    let linter_enabled = settings.linter_enabled.unwrap_or(true);
    let auto_refresh = settings.auto_refresh.unwrap_or(true);
    let auto_refresh_interval_secs = settings.auto_refresh_interval_secs.unwrap_or(2.0);
    let show_diagram_controls = settings.slideshow_show_diagram_controls.unwrap_or(true);

    let no_extension = settings.no_extension.unwrap_or(false);

    let linter_block = if settings.linter_enabled.is_some() {
        format!(
            r#",
  "linter": {{
    "enabled": {}
  }}"#,
            linter_enabled
        )
    } else {
        String::new()
    };

    let workspace_dir = workspace_dir.map(|dir| serde_json::json!(dir.to_string_lossy()));
    let workspace_block = match (workspace_dir, no_extension) {
        (Some(dir), true) => format!(
            r#",
  "workspace": {{
    "last_workspace": {},
    "visible_extensions": ["md", "markdown", "txt", ""]
  }}"#,
            dir
        ),
        (Some(dir), false) => format!(
            r#",
  "workspace": {{
    "last_workspace": {}
  }}"#,
            dir
        ),
        (None, true) => r#",
  "workspace": {
    "visible_extensions": ["md", "markdown", "txt", ""]
  }"#
        .to_string(),
        (None, false) => String::new(),
    };

    let locale = serde_json::json!(locale);
    let theme_str = serde_json::json!(theme_str);
    let preset = serde_json::json!(preset);

    format!(
        r#"{{
  "version": "{app_version}",
  "terms_accepted_version": "1.0",
  "language": {locale},
  "theme": {{
    "theme": {theme_str},
    "preset": {preset}
  }},
  "layout": {{
    "explorer_default_visible": {explorer_visible}
  }},
  "behavior": {{
    "auto_refresh": {auto_refresh},
    "auto_refresh_interval_secs": {auto_refresh_interval_secs},
    "slideshow_show_diagram_controls": {show_diagram_controls}
  }},
  "updates": {{
    "interval": "Never",
    "previous_app_version": "{app_version}"
  }}{workspace_block}{linter_block}
}}"#
    )
}
