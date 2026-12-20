use super::ThemeBridgeOps;
use eframe::egui;
use katana_core::markdown::color_preset::DiagramColorPreset;
const HEADING_SIZE_RATIO: f32 = 1.5;
const SMALL_SIZE_RATIO: f32 = 0.75;
pub(super) const CUSTOM_FONT_INSTALLED_KEY: &str = "katana_custom_font_installed";
impl ThemeBridgeOps {
    pub fn apply_font_size(ctx: &egui::Context, font_size: f32) {
        ctx.global_style_mut(|style| {
            let heading = font_size * HEADING_SIZE_RATIO;
            let small = font_size * SMALL_SIZE_RATIO;
            for (text_style, font_id) in style.text_styles.iter_mut() {
                match text_style {
                    egui::TextStyle::Heading => font_id.size = heading,
                    egui::TextStyle::Small => font_id.size = small,
                    _ => font_id.size = font_size,
                }
            }
        });
    }

    pub fn apply_font_family(ctx: &egui::Context, family_name: &str) {
        tracing::debug!("apply_font_family: Start ({family_name})");
        let default_family = Self::install_font(ctx, family_name);
        tracing::debug!("apply_font_family: End ({family_name})");

        ctx.global_style_mut(|style| {
            for (text_style, font_id) in style.text_styles.iter_mut() {
                if *text_style != egui::TextStyle::Monospace {
                    font_id.family = default_family.clone();
                }
            }
        });
    }
    fn install_font(ctx: &egui::Context, family_name: &str) -> egui::FontFamily {
        let preset = DiagramColorPreset::current();
        let custom = if matches!(family_name, "Proportional" | "Monospace") {
            None
        } else {
            katana_platform::os_fonts::OsFontScanner::cached_fonts()
                .iter()
                .find(|(name, _)| name == family_name)
        };
        Self::update_fonts(
            ctx,
            preset,
            custom.map(|(name, path)| (name.as_str(), path.as_str())),
        );
        if family_name == "Monospace" {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        }
    }
    fn update_fonts(
        ctx: &egui::Context,
        preset: &DiagramColorPreset,
        custom: Option<(&str, &str)>,
    ) {
        let custom_font_id = egui::Id::new(CUSTOM_FONT_INSTALLED_KEY);
        let custom_font_was_installed =
            ctx.data(|data| data.get_temp::<bool>(custom_font_id).unwrap_or(false));

        /* WHY: The standard families are already installed during GUI setup. Reinstalling them
         * on the first settings poll duplicated every owned font payload. */
        if let Some((name, path)) = custom {
            crate::font_loader::SystemFontLoader::setup_fonts(ctx, preset, Some(path), Some(name));
            ctx.data_mut(|data| data.insert_temp(custom_font_id, true));
        } else if custom_font_was_installed {
            crate::font_loader::SystemFontLoader::setup_fonts(ctx, preset, None, None);
            ctx.data_mut(|data| data.remove_temp::<bool>(custom_font_id));
        }
    }
}
