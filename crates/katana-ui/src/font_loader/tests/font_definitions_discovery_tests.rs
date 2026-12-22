#[test]
fn test_build_font_definitions_no_candidates() {
    let fonts = SystemFontLoader::build_font_definitions(&[], &[], &[], None, None).into_inner();
    assert!(!fonts.font_data.contains_key("cjk_font"));
    assert!(!fonts.font_data.contains_key("MyCustomFont"));
    assert!(
        !fonts
            .families
            .contains_key(&FontFamily::Name("MarkdownProportional".into()))
    );
}

#[test]
fn test_build_font_definitions_includes_emoji_candidates_for_ui_families() {
    let tmp = TempDir::new().unwrap();
    let font_path = tmp.path().join("emoji.ttf");
    fs::write(&font_path, "").unwrap();
    let path_str = font_path.to_str().unwrap();
    let proportional_path = tmp.path().join("proportional.ttf");
    fs::write(&proportional_path, "").unwrap();

    let fonts = SystemFontLoader::build_font_definitions(
        &[proportional_path.to_str().unwrap()],
        &[],
        &[path_str],
        None,
        None,
    )
    .into_inner();

    let emoji_name = "emoji";
    assert!(
        fonts.font_data.contains_key(emoji_name),
        "preview emoji should be included in global egui font families as fallbacks"
    );
    let prop_list = fonts.families.get(&FontFamily::Proportional).unwrap();
    assert!(prop_list.contains(&emoji_name.to_string()));
    let mono_list = fonts.families.get(&FontFamily::Monospace).unwrap();
    assert!(mono_list.contains(&emoji_name.to_string()));
    let markdown = FontFamily::Name("MarkdownProportional".into());
    let markdown_list = fonts.families.get(&markdown).unwrap();
    assert_eq!(
        markdown_list.first().map(String::as_str),
        Some("proportional_markdown")
    );
    assert!(markdown_list.contains(&emoji_name.to_string()));
}

#[test]
fn test_custom_font_injection() {
    let tmp = TempDir::new().unwrap();
    let custom_font_path = tmp.path().join("custom.ttf");
    fs::write(&custom_font_path, "").unwrap();
    let path_str = custom_font_path.to_str().unwrap();

    let fonts = SystemFontLoader::build_font_definitions(
        &[],
        &[],
        &[],
        Some(path_str),
        Some("MyCustomFont"),
    );

    assert!(fonts.fonts().font_data.contains_key("MyCustomFont"));
    let prop_list = fonts
        .fonts()
        .families
        .get(&FontFamily::Proportional)
        .unwrap();
    assert_eq!(prop_list.first().unwrap(), "MyCustomFont");
}

#[test]
fn custom_font_remains_primary_for_markdown_preview() {
    let tmp = TempDir::new().unwrap();
    let proportional = tmp.path().join("proportional.ttf");
    let custom = tmp.path().join("custom.ttf");
    fs::write(&proportional, "").unwrap();
    fs::write(&custom, "").unwrap();
    let fonts = SystemFontLoader::build_font_definitions(
        &[proportional.to_str().unwrap()],
        &[],
        &[],
        Some(custom.to_str().unwrap()),
        Some("MyCustomFont"),
    );
    let markdown = FontFamily::Name("MarkdownProportional".into());
    let list = fonts.fonts().families.get(&markdown).unwrap();
    assert_eq!(list.first().map(String::as_str), Some("MyCustomFont"));
    let defaults = egui::FontDefinitions::default();
    assert!(
        defaults.families[&FontFamily::Proportional]
            .iter()
            .all(|name| list.contains(name))
    );
    assert_eq!(
        list.get(1).map(String::as_str),
        Some("proportional_markdown")
    );
}

#[test]
fn test_custom_font_injection_invalid_path() {
    let fonts = SystemFontLoader::build_font_definitions(
        &[],
        &[],
        &[],
        Some("/path/does/not/exist.ttf"),
        Some("MyCustomFont"),
    );

    assert!(!fonts.fonts().font_data.contains_key("MyCustomFont"));
}
