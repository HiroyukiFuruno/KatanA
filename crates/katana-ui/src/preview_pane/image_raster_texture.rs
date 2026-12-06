use super::ViewerState;
use eframe::egui;
use image::{ImageBuffer, Rgba};
use katana_core::markdown::svg_rasterize::RasterizedSvg;

const MAX_TEXTURE_SIDE: usize = 2048;

pub(super) fn resolve_texture(
    ui: &egui::Ui,
    state: &mut Option<&mut ViewerState>,
    img: &RasterizedSvg,
    idx: usize,
    background: egui::Color32,
    replace_light_background: bool,
) -> egui::TextureHandle {
    let create = || {
        let color_image = color_image_for_texture(img, background, replace_light_background);
        ui.ctx().load_texture(
            format!("diagram_{idx}"),
            color_image,
            egui::TextureOptions::LINEAR,
        )
    };
    let Some(state) = state.as_mut() else {
        return create();
    };
    if state.texture.is_none() || state.texture_background != Some(background) {
        state.texture = Some(create());
        state.texture_background = Some(background);
    }
    state.texture.clone().unwrap()
}

fn color_image_for_texture(
    img: &RasterizedSvg,
    background: egui::Color32,
    replace_light_background: bool,
) -> egui::ColorImage {
    let width = img.width as usize;
    let height = img.height as usize;
    let mut rgba = img.rgba.clone();
    super::super::image_background::ImageBackgroundOps::composite_rgba_over_background(
        &mut rgba, background,
    );
    if replace_light_background {
        super::super::image_background_region::ImageBackgroundRegionOps::replace_large_light_regions(
            &mut rgba, width, height, background,
        );
    }
    resize_color_image(img, width, height, rgba)
}

fn resize_color_image(
    img: &RasterizedSvg,
    width: usize,
    height: usize,
    rgba: Vec<u8>,
) -> egui::ColorImage {
    let max_side = width.max(height);
    if max_side <= MAX_TEXTURE_SIDE {
        return egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    }
    let scale = MAX_TEXTURE_SIDE as f32 / max_side as f32;
    let resized_width = (width as f32 * scale).max(1.0).round() as u32;
    let resized_height = (height as f32 * scale).max(1.0).round() as u32;
    let Some(src) = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(width as u32, height as u32, rgba)
    else {
        return egui::ColorImage::from_rgba_unmultiplied([width, height], &img.rgba);
    };
    let resized = image::imageops::resize(
        &src,
        resized_width,
        resized_height,
        image::imageops::FilterType::Triangle,
    );
    egui::ColorImage::from_rgba_unmultiplied(
        [resized_width as usize, resized_height as usize],
        &resized.into_raw(),
    )
}
