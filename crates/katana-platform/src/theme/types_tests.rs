use super::*;
use crate::theme::preset::ThemePreset;

#[test]
fn test_rgba_with_offset() {
    let same = Rgba {
        r: 255,
        g: 255,
        b: 255,
        a: 128,
    };
    assert_eq!(same.with_offset(0.0), same);
    assert_eq!(same.with_offset(100.0).a, 255);
    assert_eq!(same.with_offset(-100.0).a, 0);
}

#[test]
fn contrast_offset_updates_only_the_seven_configured_colors() {
    let original = ThemePreset::KatanaDark.colors();
    for offset in [0.0, 50.0, 100.0, -100.0] {
        let modified = original.clone().with_contrast_offset(offset);
        let before = [
            original.system.active_file_highlight,
            original.system.button_background,
            original.system.button_active_background,
            original.code.current_line_background,
            original.code.hover_line_background,
            original.preview.hover_line_background,
            original.preview.active_line_background,
        ];
        let after = [
            modified.system.active_file_highlight,
            modified.system.button_background,
            modified.system.button_active_background,
            modified.code.current_line_background,
            modified.code.hover_line_background,
            modified.preview.hover_line_background,
            modified.preview.active_line_background,
        ];
        for (before, after) in before.into_iter().zip(after) {
            assert_eq!(after, before.with_offset(offset));
            assert_eq!((after.r, after.g, after.b), (before.r, before.g, before.b));
        }
        assert_eq!(modified.name, original.name);
        assert_eq!(modified.mode, original.mode);
        assert_eq!(modified.system.background, original.system.background);
    }
}

#[test]
fn zero_contrast_offset_preserves_the_whole_theme() {
    let original = ThemePreset::KatanaDark.colors();
    assert_eq!(original.clone().with_contrast_offset(0.0), original);
}

#[test]
fn test_theme_colors_with_contrast_offset() {
    let theme = ThemePreset::KatanaDark.colors();
    let original_hover = theme.preview.hover_line_background.a;
    let modified_theme = theme.with_contrast_offset(50.0);
    assert!(modified_theme.preview.hover_line_background.a >= original_hover);
    let theme2 = ThemePreset::KatanaDark.colors();
    let modified2 = theme2.with_contrast_offset(0.0);
    assert_eq!(
        modified2.system.active_file_highlight,
        ThemePreset::KatanaDark
            .colors()
            .system
            .active_file_highlight
    );
}

#[test]
fn test_preview_hover_line_background_default() {
    use crate::theme::colors_code::{
        DEFAULT_PREVIEW_HOVER_LINE_BACKGROUND_ALPHA, DEFAULT_PREVIEW_LINE_BACKGROUND_RGB,
    };
    let hover = super::PreviewColors::default_hover_line_background();
    assert_eq!(hover.r, DEFAULT_PREVIEW_LINE_BACKGROUND_RGB);
    assert_eq!(hover.g, DEFAULT_PREVIEW_LINE_BACKGROUND_RGB);
    assert_eq!(hover.b, DEFAULT_PREVIEW_LINE_BACKGROUND_RGB);
    assert_eq!(hover.a, DEFAULT_PREVIEW_HOVER_LINE_BACKGROUND_ALPHA);
}

#[test]
fn test_search_match_colors_default() {
    use crate::theme::colors_code::{
        DEFAULT_SEARCH_ACTIVE_A, DEFAULT_SEARCH_ACTIVE_G, DEFAULT_SEARCH_MATCH_A,
        DEFAULT_SEARCH_MATCH_R,
    };
    let c1 = super::CodeColors::default_search_match_color();
    assert_eq!(c1.r, DEFAULT_SEARCH_MATCH_R);
    assert_eq!(c1.a, DEFAULT_SEARCH_MATCH_A);
    let c2 = super::CodeColors::default_search_active_color();
    assert_eq!(c2.g, DEFAULT_SEARCH_ACTIVE_G);
    assert_eq!(c2.a, DEFAULT_SEARCH_ACTIVE_A);
}
