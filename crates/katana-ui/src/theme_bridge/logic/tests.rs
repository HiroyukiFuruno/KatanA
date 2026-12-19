use super::fonts::CUSTOM_FONT_INSTALLED_KEY;
use katana_core::markdown::color_preset::DiagramColorPreset;

use super::*;
use katana_platform::theme::{ThemeMode, ThemePreset};

fn assert_custom_font(ctx: &egui::Context, custom_name: &str) {
    assert_eq!(
        ctx.fonts(|fonts| {
            fonts
                .definitions()
                .families
                .get(&egui::FontFamily::Proportional)
                .and_then(|family| family.first())
                .cloned()
        }),
        Some(custom_name.to_string())
    );
    assert_eq!(
        ctx.data(|data| { data.get_temp::<bool>(egui::Id::new(CUSTOM_FONT_INSTALLED_KEY)) }),
        Some(true)
    );
}
fn assert_standard_fonts(
    ctx: &egui::Context,
    standard_fonts: &egui::FontDefinitions,
    reason: &str,
) {
    assert_eq!(
        &ctx.fonts(|fonts| fonts.definitions().clone()),
        standard_fonts,
        "{reason}"
    );
    assert!(
        ctx.data(|data| { data.get_temp::<bool>(egui::Id::new(CUSTOM_FONT_INSTALLED_KEY)) })
            .is_none()
    );
}
fn installed_font() -> (String, String) {
    katana_platform::os_fonts::OsFontScanner::cached_fonts()
        .iter()
        .find(|(name, _)| name != "Proportional" && name != "Monospace")
        .cloned()
        .expect("an installed OS font is required for this regression")
}
#[test]
fn apply_font_family_tracks_real_custom_font_and_restores_standard_fonts() {
    let (custom_name, custom_path) = installed_font();
    let ctx = egui::Context::default();
    let preset = DiagramColorPreset::current();
    let finish_font_frame = || {
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
    };
    crate::font_loader::SystemFontLoader::setup_fonts(&ctx, preset, None, None);
    finish_font_frame();
    let standard_fonts = ctx.fonts(|fonts| fonts.definitions().clone());

    ThemeBridgeOps::apply_font_family(&ctx, "Proportional");
    finish_font_frame();
    assert_standard_fonts(
        &ctx,
        &standard_fonts,
        "initial standard selection must not reinstall fonts",
    );
    ThemeBridgeOps::apply_font_family(&ctx, &custom_name);
    finish_font_frame();
    assert_custom_font(&ctx, &custom_name);
    ThemeBridgeOps::apply_font_family(&ctx, "Proportional");
    finish_font_frame();
    assert_standard_fonts(
        &ctx,
        &standard_fonts,
        "custom-to-standard transition must restore the installed defaults",
    );
    assert!(std::path::Path::new(&custom_path).is_file());
}

#[test]
fn test_apply_font_family_proportional() {
    let ctx = egui::Context::default();
    ThemeBridgeOps::apply_font_family(&ctx, "Proportional");
    let style = ctx.global_style();
    assert_eq!(
        style
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .family,
        egui::FontFamily::Proportional
    );
}

#[test]
fn test_apply_font_family_monospace() {
    let ctx = egui::Context::default();
    ThemeBridgeOps::apply_font_family(&ctx, "Monospace");
    let style = ctx.global_style();
    assert_eq!(
        style
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .family,
        egui::FontFamily::Monospace
    );
}

#[test]
fn visuals_from_theme_light_mode_uses_light_base() {
    let colors = ThemePreset::KatanaLight.colors();
    assert_eq!(colors.mode, ThemeMode::Light);
    let visuals = ThemeBridgeOps::visuals_from_theme(&colors);
    assert!(!visuals.dark_mode);
}

#[test]
fn visuals_from_theme_dark_mode_uses_dark_base() {
    let colors = ThemePreset::KatanaDark.colors();
    assert_eq!(colors.mode, ThemeMode::Dark);
    let visuals = ThemeBridgeOps::visuals_from_theme(&colors);
    assert!(visuals.dark_mode);
}

#[test]
fn visuals_from_theme_preserves_system_and_code_backgrounds() {
    let colors = ThemePreset::KatanaLight.colors();
    let visuals = ThemeBridgeOps::visuals_from_theme(&colors);

    assert_eq!(
        visuals.extreme_bg_color,
        ThemeBridgeOps::rgb_to_color32(colors.system.background)
    );
    assert_eq!(
        visuals.code.bg_color,
        ThemeBridgeOps::rgb_to_color32(colors.code.background)
    );
}

#[test]
fn strengthen_color_darkens_in_light_mode() {
    let base = egui::Color32::from_rgb(200, 200, 200);
    let result = strengthen_color(base, false);
    assert!(result.r() < base.r());
    assert!(result.g() < base.g());
    assert!(result.b() < base.b());
}

#[test]
fn test_color_helpers() {
    assert_eq!(
        ThemeBridgeOps::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(255, 0, 0)
    );
    assert_eq!(
        ThemeBridgeOps::from_gray(128),
        egui::Color32::from_gray(128)
    );
    assert_eq!(
        ThemeBridgeOps::from_black_alpha(128),
        egui::Color32::from_black_alpha(128)
    );
}
