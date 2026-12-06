use super::super::cancellable_read::{CancellableReader, ReadCancellation};
use crate::preview_pane::image_perf::{ImagePerf, ImageRequestTrace};
use eframe::egui;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub(super) struct ImageDecodeOps;

impl ImageDecodeOps {
    pub(super) fn load_image<F: Fn() -> bool>(
        path: &Path,
        background: egui::Color32,
        cancellation: &ReadCancellation<F>,
        trace: Option<ImageRequestTrace>,
    ) -> Result<egui::ColorImage, String> {
        cancellation.check().map_err(|error| error.to_string())?;
        let bytes = read_image_bytes(path, cancellation, trace)?;
        cancellation.check().map_err(|error| error.to_string())?;
        ImagePerf::emit(trace, "raster_decode_begin", path, format_args!(""));
        if is_svg(path) {
            return decode_svg(path, &bytes, background, cancellation, trace);
        }
        decode_bitmap(path, &bytes, background, cancellation, trace)
    }
}

fn read_image_bytes<F: Fn() -> bool>(
    path: &Path,
    cancellation: &ReadCancellation<F>,
    trace: Option<ImageRequestTrace>,
) -> Result<Vec<u8>, String> {
    ImagePerf::emit(trace, "file_open_begin", path, format_args!(""));
    let file = File::open(path).map_err(|error| error.to_string())?;
    ImagePerf::emit(trace, "file_open_end", path, format_args!(""));
    let capacity = file
        .metadata()
        .ok()
        .filter(std::fs::Metadata::is_file)
        .and_then(|metadata| usize::try_from(metadata.len()).ok());
    cancellation.check().map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    if let Some(capacity) = capacity {
        bytes
            .try_reserve(capacity)
            .map_err(|error| error.to_string())?;
    }
    let mut reader = CancellableReader::new(file, cancellation);
    ImagePerf::emit(trace, "read_begin", path, format_args!(""));
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    drop(reader);
    ImagePerf::emit(
        trace,
        "read_end",
        path,
        format_args!("bytes={}", bytes.len()),
    );
    Ok(bytes)
}

fn decode_svg<F: Fn() -> bool>(
    path: &Path,
    bytes: &[u8],
    background: egui::Color32,
    cancellation: &ReadCancellation<F>,
    trace: Option<ImageRequestTrace>,
) -> Result<egui::ColorImage, String> {
    let svg = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    cancellation.check().map_err(|error| error.to_string())?;
    let rasterized = katana_core::markdown::svg_rasterize::SvgRasterizeOps::rasterize_svg(svg, 1.0)
        .map_err(|error| error.to_string())?;
    cancellation.check().map_err(|error| error.to_string())?;
    let mut pixels = rasterized.rgba;
    super::super::image_background::ImageBackgroundOps::composite_rgba_over_background(
        &mut pixels,
        background,
    );
    cancellation.check().map_err(|error| error.to_string())?;
    ImagePerf::emit(
        trace,
        "raster_decode_end",
        path,
        format_args!("width={} height={}", rasterized.width, rasterized.height),
    );
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [rasterized.width as usize, rasterized.height as usize],
        &pixels,
    ))
}

fn decode_bitmap<F: Fn() -> bool>(
    path: &Path,
    bytes: &[u8],
    background: egui::Color32,
    cancellation: &ReadCancellation<F>,
    trace: Option<ImageRequestTrace>,
) -> Result<egui::ColorImage, String> {
    cancellation.check().map_err(|error| error.to_string())?;
    let rgba = image::load_from_memory(bytes)
        .map_err(|error| error.to_string())?
        .into_rgba8();
    cancellation.check().map_err(|error| error.to_string())?;
    let size = [rgba.width() as usize, rgba.height() as usize];
    ImagePerf::emit(
        trace,
        "raster_decode_end",
        path,
        format_args!("width={} height={}", size[0], size[1]),
    );
    let mut pixels = rgba.into_raw();
    super::super::image_background::ImageBackgroundOps::composite_rgba_over_background(
        &mut pixels,
        background,
    );
    cancellation.check().map_err(|error| error.to_string())?;
    Ok(egui::ColorImage::from_rgba_unmultiplied(size, &pixels))
}

fn is_svg(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_svg_is_rasterized_and_composited() {
        let path = std::env::temp_dir().join(format!(
            "katana-local-image-rasterize-{}.svg",
            std::process::id()
        ));
        std::fs::write(
            &path,
            br##"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="2" height="1" fill="#ff0000" fill-opacity="0.5"/></svg>"##,
        )
        .expect("test SVG should be written");
        let cancellation = ReadCancellation::new(|| false);
        let image =
            ImageDecodeOps::load_image(&path, crate::theme_bridge::WHITE, &cancellation, None)
                .expect("SVG should rasterize");
        assert_eq!(image.size(), [2, 1]);
        let pixel = image.pixels()[0].to_array();
        assert_eq!(pixel[3], 255);
        assert!(pixel[0] > pixel[1] && pixel[1] > 0);
        let _ = std::fs::remove_file(path);
    }
}
