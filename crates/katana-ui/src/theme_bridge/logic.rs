use super::types::*;
use eframe::egui;
use katana_platform::theme::{Rgb, Rgba, ThemeColors, ThemeMode};

const STROKE_NORMAL: f32 = 1.0;
const STROKE_MEDIUM: f32 = 1.5;
const STROKE_BOLD: f32 = 2.0;

const STRONG_BLEND_RATIO: f32 = 0.3;
mod fonts;
impl ThemeBridgeOps {
    pub fn visuals_from_theme(colors: &ThemeColors) -> egui::Visuals {
        let bg = Self::rgb_to_color32(colors.system.background);
        let panel_bg = Self::rgb_to_color32(colors.system.panel_background);
        let accent = Self::rgb_to_color32(colors.system.accent);
        let selection_bg = Self::rgb_to_color32(colors.system.selection);
        let code_bg = Self::rgb_to_color32(colors.code.background);
        let warning = Self::rgb_to_color32(colors.system.warning_text);
        let mut visuals = if colors.mode == ThemeMode::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        visuals.panel_fill = panel_bg;
        visuals.window_fill = bg;
        visuals.extreme_bg_color = bg;
        visuals.code.bg_color = code_bg;
        visuals.faint_bg_color = panel_bg;
        visuals.warn_fg_color = warning;

        visuals.selection.bg_fill = selection_bg;
        visuals.selection.stroke = egui::Stroke::new(STROKE_NORMAL, accent);

        visuals.override_text_color = None;
        Self::idle_widgets(&mut visuals, colors);
        Self::active_widgets(&mut visuals, colors);
        visuals
    }

    fn idle_widgets(visuals: &mut egui::Visuals, colors: &ThemeColors) {
        let panel_bg = Self::rgb_to_color32(colors.system.panel_background);
        let text = Self::rgb_to_color32(colors.system.text);
        let text_secondary = Self::rgb_to_color32(colors.system.text_secondary);
        let border = Self::rgb_to_color32(colors.system.border);
        visuals.widgets.noninteractive.bg_fill = crate::theme_bridge::TRANSPARENT;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(STROKE_NORMAL, text);
        /* WHY: All bg_stroke.width values are STROKE_NORMAL (1.0) — identical for every state. */
        /* WHY: egui's inner_margin formula: button_padding + expansion - stroke.width. */
        /* WHY: With expansion=0 and uniform stroke.width=1.0, inner_margin = button_padding - 1.0 */
        /* WHY: at rest, but the width is pre-reserved in the layout calculation. */
        /* WHY: WHY expansion=0: outer_margin = -expansion = 0, preventing the drawn frame */
        /* WHY: from overflowing the allocated rect (which causes visual "border inflation"). */
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(STROKE_NORMAL, crate::theme_bridge::INVISIBLE);
        visuals.widgets.noninteractive.expansion = 0.0;

        visuals.widgets.inactive.bg_fill = panel_bg;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(STROKE_NORMAL, text_secondary);
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(STROKE_NORMAL, crate::theme_bridge::INVISIBLE);
        visuals.widgets.inactive.expansion = 0.0;

        visuals.widgets.open.bg_fill = panel_bg;
        visuals.widgets.open.fg_stroke = egui::Stroke::new(STROKE_NORMAL, text_secondary);
        visuals.widgets.open.bg_stroke = egui::Stroke::new(STROKE_NORMAL, border);
        visuals.widgets.open.expansion = 0.0;
    }
    fn active_widgets(visuals: &mut egui::Visuals, colors: &ThemeColors) {
        let dark = colors.mode == ThemeMode::Dark;
        let text = Self::rgb_to_color32(colors.system.text);
        let accent = Self::rgb_to_color32(colors.system.accent);
        let highlight_bg = Self::rgba_to_color32(colors.system.active_file_highlight);
        visuals.widgets.hovered.bg_fill = highlight_bg;
        visuals.widgets.hovered.fg_stroke = egui::Stroke::new(STROKE_MEDIUM, accent);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(STROKE_NORMAL, accent);
        visuals.widgets.hovered.expansion = 0.0;

        let strong = strengthen_color(text, dark);
        visuals.widgets.active.bg_fill = accent;
        visuals.widgets.active.fg_stroke = egui::Stroke::new(STROKE_BOLD, strong);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(STROKE_NORMAL, accent);
        visuals.widgets.active.expansion = 0.0;
    }
    /* WHY: Converts platform Rgb to egui::Color32 for UI rendering. */
    pub fn rgb_to_color32(c: Rgb) -> egui::Color32 {
        egui::Color32::from_rgb(c.r, c.g, c.b)
    }

    /* WHY: Converts platform Rgba to egui::Color32 for UI rendering. */
    pub fn rgba_to_color32(c: Rgba) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
    }

    /* WHY: Converts egui::Color32 to platform Rgba for settings persistence. */
    pub fn color32_to_rgba(c: egui::Color32) -> Rgba {
        Rgba {
            r: c.r(),
            g: c.g(),
            b: c.b(),
            a: c.a(),
        }
    }

    /* WHY: Converts egui::Color32 to platform Rgb for theme settings. */
    pub fn color32_to_rgb(c: egui::Color32) -> Rgb {
        Rgb {
            r: c.r(),
            g: c.g(),
            b: c.b(),
        }
    }
}

fn strengthen_color(base: egui::Color32, dark: bool) -> egui::Color32 {
    let target: egui::Color32 = if dark {
        egui::Color32::WHITE
    } else {
        egui::Color32::BLACK
    };
    let lerp = |a: u8, b: u8| -> u8 {
        let a = f32::from(a);
        let b = f32::from(b);
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
        let result = (a + (b - a) * STRONG_BLEND_RATIO) as u8;
        result
    };
    egui::Color32::from_rgb(
        lerp(base.r(), target.r()),
        lerp(base.g(), target.g()),
        lerp(base.b(), target.b()),
    )
}

#[cfg(test)]
mod tests;
