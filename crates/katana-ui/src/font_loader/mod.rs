use egui::{Context, FontFamily};
use std::sync::Arc;

mod helpers;
mod named_families;
mod normalize;
pub(crate) mod office_faces;
pub(crate) mod office_font_leases;
mod types;

pub use types::{NormalizeFonts, SystemFontLoader};

use normalize::{
    LINUX_Y_OFFSET, MARKDOWN_PROPORTIONAL_Y_OFFSET_FACTOR, MONO_PRIMARY_Y_OFFSET_FACTOR,
    PROPORTIONAL_Y_OFFSET_FACTOR,
};

const MAX_UI_EMOJI_FONT_BYTES: u64 = 32 * 1024 * 1024;

impl SystemFontLoader {
    pub fn setup_fonts(
        ctx: &Context,
        preset: &katana_core::markdown::color_preset::DiagramColorPreset,
        custom_font_path: Option<&str>,
        custom_font_name: Option<&str>,
    ) {
        let normalized = Self::build_font_definitions(
            &preset.proportional_font_candidates,
            &preset.monospace_font_candidates,
            &preset.emoji_font_candidates,
            custom_font_path,
            custom_font_name,
        );
        Self::log_font_usage(&normalized);
        let is_loaded = normalized
            .fonts
            .families
            .contains_key(&Self::markdown_family());
        office_font_leases::DocumentFontLeaseManager::install_base(
            ctx,
            Arc::new(normalized.into_inner()),
        );
        let id = egui::Id::new("katana_fonts_loaded");
        ctx.data_mut(|d| d.insert_temp(id, is_loaded));

        #[cfg(debug_assertions)]
        ctx.global_style_mut(|style| {
            style.debug.debug_on_hover = false;
            style.debug.show_expand_width = false;
            style.debug.show_expand_height = false;
            style.debug.show_widget_hits = false;
        });
    }

    fn log_font_usage(normalized: &NormalizeFonts) {
        let font_count = normalized.fonts.font_data.len();
        let owned_bytes = normalized
            .fonts
            .font_data
            .values()
            .map(|font| font.font.as_ref().as_ref().len())
            .sum::<usize>();
        crate::debug_log::DebugLog::write(
            "ui_fonts_loaded",
            format_args!("font_count={font_count} owned_bytes={owned_bytes}"),
        );
    }

    pub fn build_font_definitions(
        proportional_candidates: &[&str],
        monospace_candidates: &[&str],
        emoji_candidates: &[&str],
        custom_font_path: Option<&str>,
        custom_font_name: Option<&str>,
    ) -> NormalizeFonts {
        let mut fonts = egui::FontDefinitions::default();
        Self::configure_text_fonts(&mut fonts, proportional_candidates, monospace_candidates);
        Self::configure_emoji(&mut fonts, emoji_candidates);

        if let (Some(path), Some(name)) = (custom_font_path, custom_font_name) {
            Self::inject_custom_font(&mut fonts, path, name);
        }

        let mut normalized = NormalizeFonts::new(fonts).normalize(proportional_candidates);
        named_families::NamedFontFamiliesOps::register(&mut normalized.fonts);
        normalized
    }

    fn text_tweak(y_offset_factor: f32) -> egui::FontTweak {
        egui::FontTweak {
            coords: Default::default(),
            scale: 1.0,
            y_offset_factor,
            y_offset: LINUX_Y_OFFSET,
            ..Default::default()
        }
    }

    fn configure_text_fonts(
        fonts: &mut egui::FontDefinitions,
        proportional: &[&str],
        monospace: &[&str],
    ) {
        let primary = Self::load_first_valid(
            fonts,
            proportional,
            Some(Self::text_tweak(PROPORTIONAL_Y_OFFSET_FACTOR)),
            "",
        );
        let markdown = Self::load_first_valid(
            fonts,
            proportional,
            Some(Self::text_tweak(MARKDOWN_PROPORTIONAL_Y_OFFSET_FACTOR)),
            "_markdown",
        );
        let mono = Self::load_first_valid(
            fonts,
            monospace,
            Some(Self::text_tweak(MONO_PRIMARY_Y_OFFSET_FACTOR)),
            "",
        );
        Self::set_proportional_fonts(fonts, proportional, primary.as_deref(), markdown.is_some());
        Self::set_text_fallbacks(fonts, markdown.as_deref(), mono.as_deref());
    }

    fn markdown_family() -> FontFamily {
        FontFamily::Name("MarkdownProportional".into())
    }

    fn set_proportional_fonts(
        fonts: &mut egui::FontDefinitions,
        candidates: &[&str],
        primary: Option<&str>,
        has_markdown: bool,
    ) {
        if has_markdown {
            let defaults = fonts.families[&FontFamily::Proportional].clone();
            fonts.families.insert(Self::markdown_family(), defaults);
        }
        if let Some(name) = primary {
            Self::prepend_primary(fonts, FontFamily::Proportional, name);
        }
        /* WHY: 最初のフォントが全言語を網羅しない場合に備え、追加の読み込みは一つに抑える。 */
        let tweak = Self::text_tweak(PROPORTIONAL_Y_OFFSET_FACTOR);
        for name in Self::load_additional_valid(fonts, candidates, Some(tweak), "", primary) {
            Self::append_fallback(fonts, FontFamily::Proportional, &name);
            Self::append_fallback(fonts, Self::markdown_family(), &name);
        }
    }

    fn set_text_fallbacks(
        fonts: &mut egui::FontDefinitions,
        markdown: Option<&str>,
        mono: Option<&str>,
    ) {
        if let Some(name) = mono {
            Self::prepend_primary(fonts, FontFamily::Monospace, name);
        }
        if let Some(name) = markdown {
            Self::prepend_primary(fonts, Self::markdown_family(), name);
        }
        if let Some(name) = mono {
            for family in [FontFamily::Proportional, Self::markdown_family()] {
                Self::append_fallback(fonts, family, name);
            }
        }
    }

    fn configure_emoji(fonts: &mut egui::FontDefinitions, candidates: &[&str]) {
        /* WHY: egui が解析時にデータを複製するので、巨大な絵文字フォントには既定の代替を使う。 */
        let emoji =
            Self::load_first_valid_up_to(fonts, candidates, None, "", MAX_UI_EMOJI_FONT_BYTES);
        if let Some(name) = emoji {
            for family in [
                FontFamily::Proportional,
                FontFamily::Monospace,
                Self::markdown_family(),
            ] {
                Self::append_fallback(fonts, family, &name);
            }
        }
    }
}

#[cfg(test)]
mod tests;
