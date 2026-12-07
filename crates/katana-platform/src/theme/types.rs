pub use super::colors_code::{CodeColors, PreviewColors};
use serde::{Deserialize, Serialize};

/* WHY: Whether a theme is visually dark or light. */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

pub(crate) struct ThemeOps;

impl ThemeOps {
    pub(crate) const fn lighten(color: Rgb, amount: u8) -> Rgb {
        Rgb {
            r: color.r.saturating_add(amount),
            g: color.g.saturating_add(amount),
            b: color.b.saturating_add(amount),
        }
    }

    pub(crate) const fn darken(color: Rgb, amount: u8) -> Rgb {
        Rgb {
            r: color.r.saturating_sub(amount),
            g: color.g.saturating_sub(amount),
            b: color.b.saturating_sub(amount),
        }
    }

    pub(crate) const fn to_rgba(rgb: Rgb, alpha: u8) -> Rgba {
        Rgba {
            r: rgb.r,
            g: rgb.g,
            b: rgb.b,
            a: alpha,
        }
    }
}

/* WHY: System-wide / general UI colours. */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemColors {
    pub background: Rgb,
    pub panel_background: Rgb,
    pub text: Rgb,
    pub text_secondary: Rgb,
    /* WHY: Text color for success messages */
    pub success_text: Rgb,
    /* WHY: Text color for warning messages */
    pub warning_text: Rgb,
    /* WHY: Text color for error messages */
    pub error_text: Rgb,
    pub accent: Rgb,
    pub title_bar_text: Rgb,
    pub file_tree_text: Rgb,
    pub active_file_highlight: Rgba,
    pub button_background: Rgba,
    pub button_active_background: Rgba,
    pub border: Rgb,
    pub selection: Rgb,
}

/* WHY: Complete set of UI colours for the application. */
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ThemeColors {
    /* WHY: Human-readable name (e.g. "KatanA-Dark"). */
    pub name: String,
    /* WHY: Whether this palette is dark or light. */
    pub mode: ThemeMode,
    /* WHY: System-wide colours (panels, sidebars, borders, etc). */
    pub system: SystemColors,
    /* WHY: Code block and syntax colours. */
    pub code: CodeColors,
    /* WHY: Preview pane colours. */
    pub preview: PreviewColors,
}

const OFFSET_ZERO: f32 = 0.0;
const OFFSET_DENOMINATOR: f32 = 100.0;
const ALPHA_MAX_F32: f32 = 255.0;
const ALPHA_MIN: f32 = 0.0;

impl Rgba {
    #[must_use]
    pub fn with_offset(mut self, offset_percent: f32) -> Self {
        if offset_percent == OFFSET_ZERO {
            return self;
        }
        let offset_val = ALPHA_MAX_F32 * (offset_percent / OFFSET_DENOMINATOR);
        let new_a = f32::from(self.a) + offset_val;
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
        {
            self.a = new_a.clamp(ALPHA_MIN, ALPHA_MAX_F32) as u8;
        }
        self
    }
}

impl ThemeColors {
    #[must_use]
    pub fn with_contrast_offset(mut self, offset_percent: f32) -> Self {
        if offset_percent == OFFSET_ZERO {
            return self;
        }

        for color in [
            &mut self.system.active_file_highlight,
            &mut self.system.button_background,
            &mut self.system.button_active_background,
            &mut self.code.current_line_background,
            &mut self.code.hover_line_background,
            &mut self.preview.hover_line_background,
            &mut self.preview.active_line_background,
        ] {
            *color = (*color).with_offset(offset_percent);
        }

        self
    }
}

#[cfg(test)]
mod tests {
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
}
