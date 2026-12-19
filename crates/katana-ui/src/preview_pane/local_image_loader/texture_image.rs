use super::{Arc, LocalImageLoader, LocalTextureStatus, egui};
use crate::preview_pane::{ViewerState, ViewerTextureIdentity};
use std::path::Path;

#[derive(Clone)]
pub(crate) struct LocalImageTexture {
    pub(crate) handle: egui::TextureHandle,
    pub(crate) source_size: egui::Vec2,
}

impl LocalImageTexture {
    pub(crate) fn load_for_viewer(
        context: &egui::Context,
        name: String,
        path: &Path,
        background: egui::Color32,
        loader: &LocalImageLoader,
    ) -> LocalTextureStatus {
        let max_texture_side = context.input(|input| input.max_texture_side);
        match loader.request_with_limit(path, background, max_texture_side) {
            super::LocalImageStatus::Ready(image) => {
                LocalTextureStatus::Ready(Self::load(context, name, image))
            }
            super::LocalImageStatus::Pending => LocalTextureStatus::Pending,
            super::LocalImageStatus::Failed(error) => LocalTextureStatus::Failed(error),
        }
    }

    pub(crate) fn apply_to_viewer(
        &self,
        state: &mut ViewerState,
        background: egui::Color32,
        identity: ViewerTextureIdentity,
    ) {
        state.texture_source_size = Some(self.source_size);
        state.texture = Some(self.handle.clone());
        state.texture_background = Some(background);
        state.texture_identity = Some(identity);
    }

    pub(crate) fn load(
        context: &egui::Context,
        name: String,
        image: Arc<egui::ColorImage>,
    ) -> Self {
        let source_size = image.source_size();
        let limit = context.input(|input| input.max_texture_side);
        let fitted = fit_image(image, limit);
        let upload_started = Self::log_upload_start(&name, &fitted);
        let handle = context.load_texture(name.clone(), fitted, egui::TextureOptions::LINEAR);
        Self::log_upload_end(&name, upload_started, &handle);
        Self {
            handle,
            source_size,
        }
    }

    fn log_upload_start(name: &str, image: &egui::ColorImage) -> Option<std::time::Instant> {
        let enabled = crate::preview_pane::image_perf::ImagePerf::enabled();
        let started = enabled.then(std::time::Instant::now);
        if enabled {
            crate::debug_log::DebugLog::write(
                "image_perf",
                format_args!(
                    "stage=texture_upload_cpu_begin monotonic_us={} texture_name={name:?} width={} height={} bytes={} gpu_complete=false",
                    crate::debug_log::DebugLog::monotonic_us(),
                    image.width(),
                    image.height(),
                    image.width() * image.height() * std::mem::size_of::<egui::Color32>(),
                ),
            );
        }
        started
    }

    fn log_upload_end(
        name: &str,
        started: Option<std::time::Instant>,
        handle: &egui::TextureHandle,
    ) {
        if let Some(started) = started {
            crate::debug_log::DebugLog::write(
                "image_perf",
                format_args!(
                    "stage=texture_upload_cpu_end monotonic_us={} texture_name={name:?} elapsed_us={} texture={:?} gpu_complete=false",
                    crate::debug_log::DebugLog::monotonic_us(),
                    started.elapsed().as_micros(),
                    handle.id(),
                ),
            );
        }
    }
}

impl std::ops::Deref for LocalImageTexture {
    type Target = egui::TextureHandle;

    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

pub(super) fn fit_image(image: Arc<egui::ColorImage>, limit: usize) -> Arc<egui::ColorImage> {
    let [width, height] = image.resolution();
    let longest = width.max(height);
    if longest <= limit {
        return image;
    }
    /* WHY: 元画像の表示寸法を保持し、GPUへ渡すpixelだけを実デバイスの上限内へ収める。 */
    let target_width = (width as u64 * limit as u64 / longest as u64).max(1) as u32;
    let target_height = (height as u64 * limit as u64 / longest as u64).max(1) as u32;
    let source = image::RgbaImage::from_fn(width as u32, height as u32, |x, y| {
        image::Rgba(image.pixels()[y as usize * width + x as usize].to_array())
    });
    let resized = image::imageops::resize(
        &source,
        target_width,
        target_height,
        image::imageops::FilterType::Triangle,
    );
    Arc::new(
        egui::ColorImage::from_rgba_premultiplied(
            [target_width as usize, target_height as usize],
            resized.as_raw(),
        )
        .with_source_size(image.source_size()),
    )
}
