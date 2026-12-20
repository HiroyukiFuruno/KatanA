use super::GuiSetupOps;
mod emoji_tests;
mod session;
fn init_tracing() {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
}

#[test]
fn test_load_first_font_not_found() {
    let candidates = vec!["/invalid/path/to/never/found/font.ttc"];
    let result = GuiSetupOps::load_first_font(&candidates);
    assert!(result.is_none());
}

#[test]
fn test_load_first_font_found() {
    let candidates = vec![
        "/System/Library/Fonts/AquaKana.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
    ];
    let result = GuiSetupOps::load_first_font(&candidates);
    if let Some((name, data)) = result {
        assert!(!name.is_empty());
        assert!(!data.is_empty());
    }
}

#[test]
fn test_setup_fonts_with_cjk() {
    init_tracing();
    let ctx = egui::Context::default();
    GuiSetupOps::setup_fonts(&ctx);
}

#[test]
fn test_setup_fonts_without_cjk() {
    init_tracing();
    let ctx = egui::Context::default();
    GuiSetupOps::setup_fonts_with_candidates(&ctx, &["/nonexistent/font.ttc"]);
}

#[test]
fn test_install_image_loaders_does_not_panic() {
    let ctx = egui::Context::default();
    katana_ui::svg_loader::KatanaSvgLoader::install(&ctx);
    assert!(ctx.is_loader_installed(katana_ui::svg_loader::KatanaSvgLoader::ID));
}

const PROP_CANDIDATES: &[&str] = &[
    "/System/Library/Fonts/\u{30d2}\u{30e9}\u{30ae}\u{30ce}\u{89d2}\u{30b4}\u{30b7}\u{30c3}\u{30af} W3.ttc",
    "/System/Library/Fonts/AquaKana.ttc",
];

const MONO_CANDIDATES: &[&str] = &[
    "/System/Library/Fonts/Menlo.ttc",
    "/System/Library/Fonts/Monaco.ttf",
];

#[test]
fn test_proportional_font_is_primary_in_proportional_family() {
    init_tracing();
    if GuiSetupOps::load_first_font(PROP_CANDIDATES).is_none() {
        return;
    }
    let fonts = GuiSetupOps::build_font_definitions(PROP_CANDIDATES, MONO_CANDIDATES, &[]);
    let proportional = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Proportional)
        .expect("Proportional family missing");
    let loaded_name = GuiSetupOps::load_first_font(PROP_CANDIDATES).unwrap().0;
    assert_eq!(
        proportional.first().unwrap(),
        &loaded_name,
        "CJK font SHOULD be at position 0 to dictate proper row height and fix jitter"
    );
}

#[test]
fn test_monospace_font_is_primary_in_monospace_family() {
    init_tracing();
    if GuiSetupOps::load_first_font(MONO_CANDIDATES).is_none() {
        return;
    }
    let fonts = GuiSetupOps::build_font_definitions(PROP_CANDIDATES, MONO_CANDIDATES, &[]);
    let monospace = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Monospace)
        .expect("Monospace family missing");
    let mono_name = GuiSetupOps::load_first_font(MONO_CANDIDATES).unwrap().0;
    assert_eq!(
        monospace.first().unwrap(),
        &mono_name,
        "Monospace CJK font SHOULD be at position 0 to provide correct line height"
    );
}

#[test]
fn test_proportional_font_is_cjk_fallback_in_monospace() {
    init_tracing();
    if GuiSetupOps::load_first_font(PROP_CANDIDATES).is_none()
        || GuiSetupOps::load_first_font(MONO_CANDIDATES).is_none()
    {
        return;
    }
    let fonts = GuiSetupOps::build_font_definitions(PROP_CANDIDATES, MONO_CANDIDATES, &[]);
    let monospace = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Monospace)
        .expect("Monospace family missing");
    let prop_name = GuiSetupOps::load_first_font(PROP_CANDIDATES).unwrap().0;
    let mono_fallback_name = format!("{}_mono_fallback", prop_name);
    assert!(
        monospace.contains(&mono_fallback_name),
        "Proportional font should be in Monospace family as CJK fallback"
    );
    let mono_name = GuiSetupOps::load_first_font(MONO_CANDIDATES).unwrap().0;
    let mono_pos = monospace.iter().position(|n| n == &mono_name).unwrap();
    let prop_pos = monospace
        .iter()
        .position(|n| n == &mono_fallback_name)
        .unwrap();
    assert!(
        mono_pos < prop_pos,
        "Monospace font must appear before proportional (CJK fallback)"
    );
}

#[test]
fn test_build_font_definitions_without_candidates_returns_defaults() {
    init_tracing();
    let fonts = GuiSetupOps::build_font_definitions(&["/nonexistent/font.ttc"], &[], &[]);
    let proportional = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Proportional)
        .expect("Proportional family missing");
    assert!(
        !proportional.is_empty(),
        "Proportional family should have default egui fonts"
    );
}

#[test]
fn test_setup_fonts_from_preset_does_not_panic() {
    init_tracing();
    let ctx = egui::Context::default();
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::current();
    GuiSetupOps::setup_fonts_from_preset(&ctx, preset);
}

#[test]
fn test_preset_syntax_themes_are_valid_identifiers() {
    use katana_core::markdown::color_preset::DiagramColorPreset;
    let preset = DiagramColorPreset::current();
    assert!(
        !preset.syntax_theme_dark.is_empty(),
        "syntax_theme_dark must not be empty"
    );
    assert!(
        !preset.syntax_theme_light.is_empty(),
        "syntax_theme_light must not be empty"
    );
}

#[test]
fn test_preset_preview_text_is_valid_hex_color() {
    use katana_core::markdown::color_preset::DiagramColorPreset;
    let preset = DiagramColorPreset::current();
    let parsed = DiagramColorPreset::parse_hex_rgb(preset.preview_text);
    assert!(
        parsed.is_some(),
        "preview_text '{}' must be a valid #RRGGBB hex",
        preset.preview_text
    );
}

#[test]
fn test_preset_dark_and_light_have_different_preview_text() {
    use katana_core::markdown::color_preset::DiagramColorPreset;
    assert_ne!(
        DiagramColorPreset::dark().preview_text,
        DiagramColorPreset::light().preview_text,
        "DARK and LIGHT presets should have different preview text colors"
    );
}
