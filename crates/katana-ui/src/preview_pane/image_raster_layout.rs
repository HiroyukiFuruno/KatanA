use super::{RasterizedSvg, ViewerState};
use eframe::egui::{self, Vec2};

pub(super) struct RasterizedLayout {
    pub(super) base_size: Vec2,
    pub(super) container_height: f32,
    pub(super) container_rect: egui::Rect,
    pub(super) response: egui::Response,
}

impl RasterizedLayout {
    pub(super) fn prepare(
        ui: &mut egui::Ui,
        img: &RasterizedSvg,
        show_controls: bool,
        has_state: bool,
    ) -> (Self, egui::Color32) {
        let layout = Self::allocate(ui, img, show_controls, has_state);
        super::super::image_background::ImageBackgroundOps::paint(ui, layout.container_rect);
        let background = super::super::image_background::ImageBackgroundOps::preview_background(
            ui.ctx(),
            ui.visuals().window_fill(),
        );
        (layout, background)
    }

    pub(super) fn allocate(
        ui: &mut egui::Ui,
        img: &RasterizedSvg,
        show_controls: bool,
        has_state: bool,
    ) -> Self {
        let max_width = ui.available_width();
        let display_width = img.display_width.max(1.0);
        let display_height = img.display_height.max(1.0);
        let base_scale = (max_width / display_width).min(1.0);
        let base_size = Vec2::new(display_width * base_scale, display_height * base_scale);
        let container_height = if show_controls && has_state {
            base_size
                .y
                .max(crate::diagram_controller::DiagramControllerOps::minimum_image_height())
        } else {
            base_size.y
        };
        let sense = if show_controls {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::hover()
        };
        let (container_rect, response) =
            ui.allocate_exact_size(Vec2::new(max_width, container_height), sense);
        Self {
            base_size,
            container_height,
            container_rect,
            response,
        }
    }

    pub(super) fn image_rect(&self, zoom: f32, pan: egui::Vec2) -> egui::Rect {
        let x_offset = (self.container_rect.width() - self.base_size.x).max(0.0) / 2.0;
        let y_offset = (self.container_height - self.base_size.y).max(0.0) / 2.0;
        let image_pos = self.container_rect.min + egui::vec2(x_offset, y_offset) + pan;
        egui::Rect::from_min_size(image_pos, self.base_size * zoom)
    }

    pub(super) fn paint_image(
        &self,
        ui: &mut egui::Ui,
        texture: egui::TextureId,
        image_rect: egui::Rect,
    ) {
        ui.painter().with_clip_rect(self.container_rect).image(
            texture,
            image_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            crate::theme_bridge::WHITE,
        );
    }

    pub(super) fn paint(
        &self,
        ui: &mut egui::Ui,
        texture: egui::TextureId,
        zoom: f32,
        pan: egui::Vec2,
        draw_background: impl FnOnce(&mut egui::Ui, egui::Rect, bool),
    ) {
        let image_rect = self.image_rect(zoom, pan);
        self.paint_image(ui, texture, image_rect);
        draw_background(ui, self.container_rect, self.response.hovered());
    }

    pub(super) fn draw_controls(
        &self,
        ui: &mut egui::Ui,
        state: &mut ViewerState,
        fullscreen_request: Option<&mut Option<usize>>,
        idx: usize,
    ) -> egui::Rect {
        #[cfg(feature = "screenshot-test-hooks")]
        crate::preview_pane::overlay_inspection::PreviewOverlayInspectionOps::increment(
            ui.ctx(),
            |inspection| inspection.diagram_control_renders += 1,
        );
        if crate::diagram_controller::DiagramControllerOps::draw_fullscreen_button(
            ui,
            self.container_rect,
        ) && let Some(request) = fullscreen_request
        {
            *request = Some(idx);
        }
        crate::diagram_controller::DiagramControllerOps::draw_controls_below(ui, state)
    }
}
