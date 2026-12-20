use super::image_raster::{MAX_ZOOM, MIN_ZOOM};
use super::section_local_images::LocalImageLoadingContext;
use crate::preview_pane::{ViewerState, ViewerTextureIdentity};
use eframe::egui::{self, Vec2};

const IMAGE_LOADING_REPAINT_INTERVAL_MS: u64 = 16;

pub use super::types::ImageLogicOps;

mod options;
pub(crate) use options::LocalImageDisplayOptions;
mod texture;
impl ImageLogicOps {
    pub(crate) fn show_local_image_with_context(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        id: usize,
        loader: &super::local_image_loader::LocalImageLoader,
        options: LocalImageDisplayOptions<'_>,
        draw_background: impl FnOnce(&mut egui::Ui, egui::Rect, bool),
    ) -> Option<egui::Rect> {
        let mut viewer_state = options.viewer_state;
        let fullscreen_request = options.fullscreen_request;
        let request = Self::texture_request(ui, path, id, loader, options.loading_context);
        let (texture_handle, size) = match request.load(ui, viewer_state.as_deref_mut()) {
            Ok(value) => value?,
            Err(error) => {
                return Some(
                    ui.label(&crate::i18n::I18nOps::get().preview.missing_image)
                        .on_hover_text(error)
                        .rect,
                );
            }
        };
        Some(Self::paint_local(
            ui,
            request,
            texture_handle,
            size,
            viewer_state,
            fullscreen_request,
            draw_background,
        ))
    }
    fn paint_local(
        ui: &mut egui::Ui,
        request: texture::TextureRequest<'_>,
        texture_handle: egui::TextureHandle,
        size: Vec2,
        mut viewer_state: Option<&mut ViewerState>,
        fullscreen_request: Option<&mut Option<usize>>,
        draw_background: impl FnOnce(&mut egui::Ui, egui::Rect, bool),
    ) -> egui::Rect {
        let (width, height) = (size.x, size.y);
        let texture::TextureRequest {
            loader, path, id, ..
        } = request;
        let max_w = ui.available_width();
        let base_scale = (max_w / width).min(1.0);

        let zoom = viewer_state.as_ref().map_or(1.0, |s| s.zoom);
        let pan = viewer_state.as_ref().map_or(egui::Vec2::ZERO, |s| s.pan);

        let base_size = Vec2::new(width * base_scale, height * base_scale);
        let zoomed_size = base_size * zoom;

        let (container_rect, response) = Self::image_response(ui, base_size, max_w, path);
        draw_background(ui, container_rect, response.hovered());
        Self::interact_image(ui, &response, viewer_state.as_deref_mut());
        let x_offset = (max_w - base_size.x).max(0.0) / 2.0;
        let image_pos = container_rect.min + egui::vec2(x_offset, 0.0) + pan;
        let image_rect = egui::Rect::from_min_size(image_pos, zoomed_size);

        ui.painter().with_clip_rect(container_rect).image(
            texture_handle.id(),
            image_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            crate::theme_bridge::WHITE,
        );
        loader.trace_mesh_added(path, texture_handle.id());

        Self::image_controls(ui, container_rect, viewer_state, id, fullscreen_request)
    }
    fn image_response(
        ui: &mut egui::Ui,
        base_size: Vec2,
        max_w: f32,
        path: &std::path::Path,
    ) -> (egui::Rect, egui::Response) {
        let (container_rect, response) = ui.allocate_exact_size(
            Vec2::new(
                max_w,
                base_size
                    .y
                    .max(crate::diagram_controller::DiagramControllerOps::minimum_image_height()),
            ),
            egui::Sense::click_and_drag(),
        );
        super::image_background::ImageBackgroundOps::paint(ui, container_rect);

        response.context_menu(|ui| {
            if ui
                .button(&crate::i18n::I18nOps::get().action.reveal_in_os)
                .clicked()
            {
                let _ = open::that(path);
                ui.close();
            }
        });

        (container_rect, response)
    }
    fn interact_image(
        ui: &egui::Ui,
        response: &egui::Response,
        viewer_state: Option<&mut ViewerState>,
    ) {
        if let Some(state) = viewer_state
            && response.hovered()
        {
            let zoom_delta = ui.input(|i| i.zoom_delta());
            if zoom_delta != 1.0 {
                state.zoom = (state.zoom * zoom_delta).clamp(MIN_ZOOM, MAX_ZOOM);
            }
            if response.dragged() {
                state.pan += response.drag_delta();
            }
        }
    }
    fn image_controls(
        ui: &mut egui::Ui,
        container_rect: egui::Rect,
        viewer_state: Option<&mut ViewerState>,
        id: usize,
        fullscreen_request: Option<&mut Option<usize>>,
    ) -> egui::Rect {
        if let Some(state) = viewer_state {
            #[cfg(feature = "screenshot-test-hooks")]
            crate::preview_pane::overlay_inspection::PreviewOverlayInspectionOps::increment(
                ui.ctx(),
                |inspection| {
                    inspection.image_control_renders += 1;
                },
            );
            if crate::diagram_controller::DiagramControllerOps::draw_fullscreen_button(
                ui,
                container_rect,
            ) && let Some(req) = fullscreen_request
            {
                *req = Some(id);
            }
            let controls_rect =
                crate::diagram_controller::DiagramControllerOps::draw_controls_below(ui, state);
            return container_rect.union(controls_rect);
        }

        container_rect
    }
}

impl ImageLogicOps {
    fn texture_request<'a>(
        ui: &egui::Ui,
        path: &'a std::path::Path,
        id: usize,
        loader: &'a super::local_image_loader::LocalImageLoader,
        loading_context: LocalImageLoadingContext,
    ) -> texture::TextureRequest<'a> {
        let preview_background = super::image_background::ImageBackgroundOps::preview_background(
            ui.ctx(),
            ui.visuals().window_fill(),
        );
        loader.set_repaint_context(ui.ctx());

        texture::TextureRequest {
            path,
            loader,
            id,
            preview_background,
            loading_context,
        }
    }
}
