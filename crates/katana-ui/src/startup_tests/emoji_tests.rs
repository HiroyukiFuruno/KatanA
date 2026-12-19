use super::*;
const EMOJI_CANDIDATES: &[&str] = &[
    "/System/Library/Fonts/Apple Color Emoji.ttc",
    "C:/Windows/Fonts/seguiemj.ttf",
    "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
];

#[test]
#[cfg(target_os = "macos")]
fn test_emoji_font_available_on_macos() {
    let result = GuiSetupOps::load_first_font(EMOJI_CANDIDATES);
    assert!(
        result.is_some(),
        "Apple Color Emoji font should be available on macOS"
    );
}

#[test]
fn test_emoji_font_size_limit_is_respected_in_proportional_family() {
    init_tracing();
    let Some((emoji_name, emoji_data)) = GuiSetupOps::load_first_font(EMOJI_CANDIDATES) else {
        return;
    };
    let expected_present = emoji_data.len() <= 32 * 1024 * 1024;
    drop(emoji_data);
    let fonts =
        GuiSetupOps::build_font_definitions(PROP_CANDIDATES, MONO_CANDIDATES, EMOJI_CANDIDATES);
    let proportional = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Proportional)
        .expect("Proportional family missing");
    assert_eq!(
        proportional.contains(&emoji_name),
        expected_present,
        "emoji font presence must follow the 32 MiB size limit"
    );
}

#[test]
fn test_emoji_font_size_limit_is_respected_in_monospace_family() {
    init_tracing();
    let Some((emoji_name, emoji_data)) = GuiSetupOps::load_first_font(EMOJI_CANDIDATES) else {
        return;
    };
    let expected_present = emoji_data.len() <= 32 * 1024 * 1024;
    drop(emoji_data);
    let fonts =
        GuiSetupOps::build_font_definitions(PROP_CANDIDATES, MONO_CANDIDATES, EMOJI_CANDIDATES);
    let monospace = fonts
        .fonts()
        .families
        .get(&egui::FontFamily::Monospace)
        .expect("Monospace family missing");
    assert_eq!(
        monospace.contains(&emoji_name),
        expected_present,
        "emoji font presence must follow the 32 MiB size limit"
    );
}

#[test]
fn test_preset_has_emoji_font_candidates() {
    use katana_core::markdown::color_preset::DiagramColorPreset;
    let preset = DiagramColorPreset::current();
    assert!(
        !preset.emoji_font_candidates.is_empty(),
        "Preset must have at least one emoji font candidate"
    );
}
