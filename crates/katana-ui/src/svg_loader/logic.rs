use super::types::*;
use std::sync::{Arc, atomic::AtomicU64};

use egui::Vec2;
use egui::mutex::Mutex;
use egui::{ColorImage, Context, load::SizeHint};
use resvg::{
    tiny_skia::Pixmap,
    usvg::{Transform, Tree},
};

impl KatanaSvgLoader {
    pub const ID: &'static str = egui::generate_loader_id!(KatanaSvgLoader);

    pub fn install(ctx: &Context) {
        egui_extras::install_image_loaders(ctx);

        ctx.include_bytes(
            "bytes://icon/copy.svg",
            include_bytes!(
                "../../../../vendor/egui_commonmark_upstream/egui_commonmark_backend/src/copy.svg"
            ),
        );
        ctx.include_bytes(
            "bytes://icon/success.svg",
            include_bytes!(
                "../../../../vendor/egui_commonmark_upstream/egui_commonmark_backend/src/check.svg"
            ),
        );

        if !ctx.is_loader_installed(crate::http_cache_loader::PersistentHttpLoader::ID) {
            ctx.add_bytes_loader(Arc::new(
                crate::http_cache_loader::PersistentHttpLoader::default(),
            ));
        }

        if !ctx.is_loader_installed(KatanaSvgLoader::ID) {
            ctx.add_image_loader(Arc::new(KatanaSvgLoader::default()));
        }
    }

    pub(super) fn is_supported(uri: &str) -> bool {
        if uri.starts_with("data:image/svg+xml") {
            return true;
        }
        let path = uri
            .split_once('?')
            .map_or(uri, |(before_query, _)| before_query);
        let path = path
            .split_once('#')
            .map_or(path, |(before_fragment, _)| before_fragment);
        path.ends_with(".svg") || uri.contains("img.shields.io")
    }

    pub(super) fn preprocess_svg_bytes(bytes: &[u8]) -> Result<String, String> {
        let svg = std::str::from_utf8(bytes).map_err(|err| err.to_string())?;
        let emoji_svg = katana_core::emoji::EmojiSvgOps::prefer_apple_color_emoji_in_svg(svg);
        Ok(
            katana_core::markdown::svg_rasterize::SvgRasterizeOps::preprocess_for_rasterizer(
                &emoji_svg,
            ),
        )
    }

    pub(crate) fn rasterize_svg_bytes_with_size(
        svg_bytes: &[u8],
        size_hint: SizeHint,
        options: &resvg::usvg::Options,
    ) -> Result<ColorImage, String> {
        use resvg::usvg::{FontdbResolver, Resolvers};
        static FONTS: std::sync::LazyLock<FontdbResolver> =
            std::sync::LazyLock::new(FontdbResolver::system);
        let resolvers = Resolvers {
            font: &*FONTS,
            ..Default::default()
        };
        let tree =
            Tree::from_data(svg_bytes, options, &resolvers).map_err(|err| err.to_string())?;
        let source_size = Vec2::new(tree.size().width(), tree.size().height());
        let (width, height) = scaled_dimensions(source_size, size_hint);
        let mut pixmap = Pixmap::new(width, height)
            .ok_or_else(|| format!("Failed to create SVG Pixmap of size {width}x{height}"))?;
        resvg::render(
            &tree,
            Transform::from_scale(width as f32 / source_size.x, height as f32 / source_size.y),
            &mut pixmap.as_mut(),
        );

        Ok(
            ColorImage::from_rgba_premultiplied([width as usize, height as usize], pixmap.data())
                .with_source_size(source_size),
        )
    }
}

fn scaled_dimensions(source_size: Vec2, size_hint: SizeHint) -> (u32, u32) {
    let scaled_size = match size_hint {
        SizeHint::Size {
            width,
            height,
            maintain_aspect_ratio,
        } => {
            if maintain_aspect_ratio {
                let mut size = source_size;
                size *= width as f32 / source_size.x;
                if size.y > height as f32 {
                    size *= height as f32 / size.y;
                }
                size
            } else {
                Vec2::new(width as _, height as _)
            }
        }
        SizeHint::Height(height) => source_size * (height as f32 / source_size.y),
        SizeHint::Width(width) => source_size * (width as f32 / source_size.x),
        SizeHint::Scale(scale) => scale.into_inner() * source_size,
    }
    .round();
    let fallback_dimension = |scaled: f32, source: f32| {
        if scaled < 1.0 { source * 2.0 } else { scaled }
    };
    (
        fallback_dimension(scaled_size.x, source_size.x) as u32,
        fallback_dimension(scaled_size.y, source_size.y) as u32,
    )
}

impl Default for KatanaSvgLoader {
    fn default() -> Self {
        let options = resvg::usvg::Options {
            font_family: "Verdana".to_string(),
            ..Default::default()
        };

        Self {
            pass_index: AtomicU64::new(0),
            cache: Mutex::new(Vec::new()),
            options,
        }
    }
}

#[cfg(test)]
mod badge_tests;
#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod load_tests;
#[cfg(test)]
mod size_tests;
