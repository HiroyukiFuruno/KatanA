    #[test]
    fn screenshot_settings_preserve_escaped_string_values() -> Result<()> {
        for input in ["quoted\"value", "back\\slash", "line\nwith\ttab", "日本語"] {
            let settings = FixtureSettings {
                locale: Some(input.to_owned()),
                theme: Some(input.to_owned()),
                preset: Some(input.to_owned()),
                ..FixtureSettings::default()
            };
            let value: serde_json::Value =
                serde_json::from_str(&build_settings_json(&settings, None))?;
            assert_eq!(value["language"], input);
            assert_eq!(value["theme"]["theme"], input);
            assert_eq!(value["theme"]["preset"], input);
            assert_eq!(value["updates"]["interval"], "Never");
        }
        Ok(())
    }


    #[test]
    fn screenshot_settings_preserve_escaped_workspace_paths() -> Result<()> {
        for workspace in [
            r"D:\a\KatanA\KatanA\target\workspace",
            r"\\?\D:\a\KatanA\KatanA\target\workspace",
            r"\\server\share\workspace",
            "/tmp/日本語 workspace/\"quoted\"",
            "/tmp/newline\nworkspace\ttab",
        ] {
            for no_extension in [false, true] {
                let settings = FixtureSettings {
                    no_extension: Some(no_extension),
                    ..FixtureSettings::default()
                };
                let json = build_settings_json(&settings, Some(Path::new(workspace)));
                let value: serde_json::Value = serde_json::from_str(&json)?;
                assert_eq!(value["workspace"]["last_workspace"], workspace);
                assert_eq!(
                    value["workspace"].get("visible_extensions").is_some(),
                    no_extension
                );
                assert_eq!(value["version"], katana_ui::about_info::APP_VERSION);
                assert_eq!(value["updates"]["interval"], "Never");
            }
        }
        Ok(())
    }


    #[test]
    fn typography_font_setting_is_written_and_invalid_sizes_are_rejected() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut fixture = Fixture::default();
        fixture.settings.font_size = Some(14.0);
        let env = setup(&fixture, root.path())?;
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(env.config_dir.join("settings.json"))?)?;
        assert_eq!(value["font"]["size"], 14.0);
        for size in [0.0, 33.0, f32::NAN, f32::INFINITY] {
            fixture.settings.font_size = Some(size);
            assert!(setup(&fixture, root.path()).is_err());
        }
        Ok(())
    }


    #[test]
    fn screenshot_settings_can_disable_diagram_controls() {
        let settings = FixtureSettings {
            slideshow_show_diagram_controls: Some(false),
            ..FixtureSettings::default()
        };

        let json = build_settings_json(&settings, None);

        assert!(json.contains(r#""slideshow_show_diagram_controls": false"#));
    }


    #[test]
    fn screenshot_settings_can_force_the_minimum_auto_refresh_interval() {
        let settings = FixtureSettings {
            auto_refresh: Some(true),
            auto_refresh_interval_secs: Some(0.25),
            ..FixtureSettings::default()
        };

        let json = build_settings_json(&settings, None);

        assert!(json.contains(r#""auto_refresh": true"#));
        assert!(json.contains(r#""auto_refresh_interval_secs": 0.25"#));
    }


    #[test]
    fn screenshot_settings_use_the_target_katana_version() {
        let json = build_settings_json(&FixtureSettings::default(), None);

        assert!(json.contains(r#""interval": "Never""#));
        assert!(json.contains(&format!(
            r#""version": "{}""#,
            katana_ui::about_info::APP_VERSION
        )));
        assert!(json.contains(&format!(
            r#""previous_app_version": "{}""#,
            katana_ui::about_info::APP_VERSION
        )));
    }


    #[test]
    fn screenshot_settings_restore_the_fixture_workspace() {
        let root = tempfile::tempdir().unwrap();
        let settings_path = root.path().join("settings.json");
        let workspace = root.path().join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        std::fs::write(
            &settings_path,
            build_settings_json(&FixtureSettings::default(), Some(&workspace)),
        )
        .unwrap();

        let loaded = JsonFileRepository::new(settings_path).load();

        assert_eq!(
            loaded.workspace.last_workspace.as_deref(),
            workspace.to_str()
        );
    }
