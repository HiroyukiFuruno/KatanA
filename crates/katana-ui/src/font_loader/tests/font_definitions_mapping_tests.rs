#[test]
fn invalid_custom_font_does_not_replace_a_loaded_system_primary() {
    let temp_dir = TempDir::new().unwrap();
    let system_font = temp_dir.path().join("system.ttf");
    fs::write(&system_font, "system font bytes").unwrap();

    let fonts = SystemFontLoader::build_font_definitions(
        &[system_font.to_str().unwrap()],
        &[],
        &[],
        Some("/path/does/not/exist.ttf"),
        Some("MissingCustomFont"),
    );
    let primary = fonts
        .fonts()
        .families
        .get(&FontFamily::Proportional)
        .and_then(|family| family.first());

    assert_ne!(primary, Some(&"MissingCustomFont".to_string()));
    assert!(!fonts.fonts().font_data.contains_key("MissingCustomFont"));
    let markdown = FontFamily::Name("MarkdownProportional".into());
    assert_eq!(
        fonts
            .fonts()
            .families
            .get(&markdown)
            .unwrap()
            .first()
            .map(String::as_str),
        Some("system_markdown")
    );
}

#[test]
fn custom_font_without_system_candidates_stays_out_of_markdown_family() {
    let temp_dir = TempDir::new().unwrap();
    let custom_font = temp_dir.path().join("custom.ttf");
    fs::write(&custom_font, "custom font bytes").unwrap();

    let fonts = SystemFontLoader::build_font_definitions(
        &[],
        &[],
        &[],
        Some(custom_font.to_str().unwrap()),
        Some("OnlyCustomFont"),
    );

    assert_eq!(
        fonts
            .fonts()
            .families
            .get(&FontFamily::Proportional)
            .and_then(|family| family.first())
            .map(String::as_str),
        Some("OnlyCustomFont")
    );
    assert!(
        !fonts
            .fonts()
            .families
            .contains_key(&FontFamily::Name("MarkdownProportional".into()))
    );
}

#[test]
#[cfg(target_os = "macos")]
fn test_macos_ui_font_setup_does_not_own_the_giant_apple_color_emoji_payload() {
    let preset = DiagramColorPreset::current();
    let fonts = SystemFontLoader::build_font_definitions(
        &preset.proportional_font_candidates,
        &preset.monospace_font_candidates,
        &preset.emoji_font_candidates,
        None,
        None,
    );
    let proportional = fonts
        .fonts()
        .families
        .get(&FontFamily::Proportional)
        .expect("proportional family");
    assert!(
        !proportional.contains(&APPLE_COLOR_EMOJI_FONT_NAME.to_string()),
        "the built-in Noto emoji fallback must avoid a 183 MiB startup allocation"
    );

    let monospace = fonts
        .fonts()
        .families
        .get(&FontFamily::Monospace)
        .expect("monospace family");
    assert!(
        !monospace.contains(&APPLE_COLOR_EMOJI_FONT_NAME.to_string()),
        "the built-in Noto emoji fallback must avoid a 183 MiB startup allocation"
    );
    let owned_bytes = fonts
        .fonts()
        .font_data
        .values()
        .map(|font| font.font.as_ref().as_ref().len())
        .sum::<usize>();
    assert!(
        owned_bytes <= 128 * 1024 * 1024,
        "UI-owned font payload must stay below 128 MiB, got {owned_bytes} bytes"
    );
}

#[test]
fn test_proportional_primary_y_offset_matches_constant() {
    let tmp = TempDir::new().unwrap();
    let font_path = tmp.path().join("prop.ttf");
    fs::write(&font_path, "").unwrap();
    let path_str = font_path.to_str().unwrap();

    let fonts = SystemFontLoader::build_font_definitions(
        &[path_str], // Force our candidate to be found
        &[],
        &[],
        None,
        None,
    );

    let prop_primary = fonts
        .fonts()
        .families
        .get(&FontFamily::Proportional)
        .and_then(|list| list.first())
        .cloned();

    if let Some(name) = prop_primary {
        let font_data = fonts.fonts().font_data.get(&name).expect("font data");
        let y_offset = font_data.tweak.y_offset_factor;
        let expected = crate::font_loader::PROPORTIONAL_Y_OFFSET_FACTOR;
        assert!(
            (y_offset - expected).abs() < 0.001,
            "Proportional primary font y_offset_factor must match PROPORTIONAL_Y_OFFSET_FACTOR ({}). Got: {}.",
            expected,
            y_offset
        );
    }
}
