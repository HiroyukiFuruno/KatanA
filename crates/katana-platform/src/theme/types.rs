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
#[path = "types_tests.rs"]
mod tests;
