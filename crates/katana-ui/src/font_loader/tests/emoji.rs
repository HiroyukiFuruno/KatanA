/* WHY: Verification that the built-in emoji fallback survives excluding giant system fonts. */

use super::*;
use egui::FontId;

#[test]
fn test_builtin_emoji_fallback_renders_without_system_payload() {
    let ctx = egui::Context::default();
    ctx.set_fonts(FontDefinitions::default());

    let mut glyph = None;
    crate::test_ui::TestUiOps::run(&ctx, Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let galley = ui.painter().layout_no_wrap(
                "🌍".to_owned(),
                FontId::new(24.0, FontFamily::Proportional),
                egui::Color32::WHITE,
            );
            glyph = galley
                .rows
                .first()
                .and_then(|row| row.glyphs.first())
                .copied();
        });
    });

    let glyph = glyph.expect("emoji glyph should be laid out");
    assert!(
        !glyph.uv_rect.is_nothing(),
        "the built-in emoji fallback should rasterize a visible glyph"
    );
}

#[test]
fn markdown_family_lays_out_text_with_system_fonts() {
    let preset = DiagramColorPreset::current();
    let custom_font = preset
        .proportional_font_candidates
        .iter()
        .copied()
        .find(|path| std::path::Path::new(path).is_file())
        .expect("system proportional font");
    let fonts = SystemFontLoader::build_font_definitions(
        &preset.proportional_font_candidates,
        &preset.monospace_font_candidates,
        &preset.emoji_font_candidates,
        Some(custom_font),
        Some("PreviewCustom"),
    );
    let setup_ctx = egui::Context::default();
    SystemFontLoader::setup_fonts(&setup_ctx, preset, Some(custom_font), Some("PreviewCustom"));
    assert_eq!(
        setup_ctx.data(|data| data.get_temp::<bool>(egui::Id::new("katana_fonts_loaded"))),
        Some(true)
    );
    let family = FontFamily::Name("MarkdownProportional".into());
    assert_eq!(
        fonts
            .fonts()
            .families
            .get(&family)
            .unwrap()
            .first()
            .map(String::as_str),
        Some("PreviewCustom")
    );
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts.into_inner());
    crate::test_ui::TestUiOps::run(&ctx, Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let family = FontFamily::Name("MarkdownProportional".into());
            let galley = ui.painter().layout_no_wrap(
                "Markdown".to_owned(),
                FontId::new(16.0, family),
                egui::Color32::WHITE,
            );
            assert!(galley.size().x > 0.0);
        });
    });
}

#[test]
fn preview_uses_registered_markdown_family() {
    let ctx = egui::Context::default();
    SystemFontLoader::setup_fonts(&ctx, DiagramColorPreset::current(), None, None);
    assert_eq!(
        ctx.data(|data| data.get_temp::<bool>(egui::Id::new("katana_fonts_loaded"))),
        Some(true)
    );
    crate::test_ui::TestUiOps::run(&ctx, Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::preview_pane::PreviewPaneUtilsOps::with_preview_text_style(ui, |ui| {
                let body = ui.style().text_styles.get(&egui::TextStyle::Body).unwrap();
                assert_eq!(body.family, FontFamily::Name("MarkdownProportional".into()));
            });
        });
    });
}
