/* WHY: Verification of common baseline alignment for mixed English and Japanese text. */

use super::*;
#[cfg(target_os = "macos")]
use egui::{Context, FontId};

#[cfg(target_os = "macos")]
fn assert_font_jitter(context_name: &str, font_size: f32) {
    let preset = DiagramColorPreset::current();
    let fonts = SystemFontLoader::build_font_definitions(
        &preset.proportional_font_candidates,
        &preset.monospace_font_candidates,
        &preset.emoji_font_candidates,
        None,
        None,
    );
    let ctx = Context::default();
    ctx.set_fonts(fonts.into_inner());

    let text = format!(
        "Katana — {} Lambda\u{30a2}\u{30c3}\u{30d7}\u{30c7}\u{30fc}\u{30c8}\u{624b}\u{9806}.md",
        context_name
    );
    let mut eng_glyph = None;
    let mut jpn_glyph = None;

    crate::test_ui::TestUiOps::run(&ctx, Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let galley = ui.painter().layout_no_wrap(
                text.clone(),
                FontId::proportional(font_size),
                egui::Color32::WHITE,
            );
            eng_glyph = galley.rows[0].glyphs.iter().find(|g| g.chr == 'L').copied();
            jpn_glyph = galley.rows[0]
                .glyphs
                .iter()
                .find(|g| g.chr == '\u{30a2}')
                .copied();
        });
    });

    let eng_glyph = eng_glyph.expect("English char not found");
    let jpn_glyph = jpn_glyph.expect("Japanese char not found");

    assert_eq!(
        eng_glyph.pos.y, jpn_glyph.pos.y,
        "\u{30ac}\u{30bf}\u{30c4}\u{30ad} (Jitter) in {}: English 'L' y={} vs Japanese '\u{30a2}' y={}",
        context_name, eng_glyph.pos.y, jpn_glyph.pos.y
    );
}

include!("jitter_baseline_tests.rs");
include!("jitter_platform_tests.rs");
