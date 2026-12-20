use super::*;
use katana_platform::theme::Rgb;

const TABLE_HEADER_ALPHA: f32 = 0.3;
const TABLE_STRIPE_ALPHA: f32 = 0.1;

impl KatanaApp {
    pub(in crate::shell_ui) fn apply_theme(
        &mut self,
        ctx: &egui::Context,
        theme_colors: &katana_platform::theme::ThemeColors,
    ) {
        let dark = theme_colors.mode == katana_platform::theme::ThemeMode::Dark;
        ctx.set_visuals(crate::theme_bridge::ThemeBridgeOps::visuals_from_theme(
            theme_colors,
        ));
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("katana_theme_colors"), theme_colors.clone()));
        ctx.global_style_mut(|s| s.spacing.scroll.floating = false);
        katana_core::markdown::color_preset::DiagramColorPreset::set_dark_mode(dark);

        set_diagram_theme(theme_colors, dark);
        self.presentation.cached_theme = Some(theme_colors.clone());
        if matches!(self.pending_action, AppAction::None) {
            self.pending_action = AppAction::RefreshDiagrams;
        }
    }
}
fn set_diagram_theme(theme_colors: &katana_platform::theme::ThemeColors, dark: bool) {
    katana_core::markdown::DiagramThemeSnapshot::set_current_override(
        katana_core::markdown::DiagramThemeOverride {
            name: theme_colors.name.clone(),
            is_dark: dark,
            background: rgb_hex(theme_colors.preview.background),
            text: rgb_hex(theme_colors.preview.text),
            preview_text: rgb_hex(theme_colors.preview.text),
            table_border: Some(rgb_hex(theme_colors.preview.border)),
            table_header_background: Some(blended_preview_selection_hex(
                theme_colors.preview.selection,
                theme_colors.preview.background,
                TABLE_HEADER_ALPHA,
            )),
            table_even_row_background: Some(blended_preview_selection_hex(
                theme_colors.preview.selection,
                theme_colors.preview.background,
                TABLE_STRIPE_ALPHA,
            )),
        },
    );
}
fn rgb_hex(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn blended_preview_selection_hex(selection: Rgb, background: Rgb, alpha: f32) -> String {
    let background = crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(background);
    let selection = crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(selection);
    let blended = background.blend(selection.gamma_multiply(alpha));
    format!("#{:02x}{:02x}{:02x}", blended.r(), blended.g(), blended.b())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blended_preview_selection_hex_matches_viewer_table_fill_over_background() {
        let selection = Rgb {
            r: 0,
            g: 120,
            b: 212,
        };
        let background = Rgb {
            r: 30,
            g: 30,
            b: 30,
        };

        let hex = blended_preview_selection_hex(selection, background, TABLE_HEADER_ALPHA);

        assert_eq!(hex, "#153955");
    }
}
