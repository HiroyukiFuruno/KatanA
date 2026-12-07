use super::layout::RasterizedLayout;
use super::{ImageLogicOps, MAX_ZOOM, MIN_ZOOM, RasterizedSvg, ViewerState};
use eframe::egui;

impl ImageLogicOps {
    pub(super) fn apply_raster_pointer_input(
        ui: &egui::Ui,
        state: &mut ViewerState,
        response: &egui::Response,
    ) {
        if response.hovered() {
            let zoom_delta = ui.input(|input| input.zoom_delta());
            if zoom_delta != 1.0 {
                state.zoom = (state.zoom * zoom_delta).clamp(MIN_ZOOM, MAX_ZOOM);
            }
        }
        /* WHY: 押下後に画像領域から出ても、開始済みのドラッグは継続する。 */
        if response.dragged() {
            state.pan += response.drag_delta();
        }
    }
}

pub(super) fn prepare(
    ui: &egui::Ui,
    state: &mut Option<&mut ViewerState>,
    img: &RasterizedSvg,
    background: egui::Color32,
    show_controls: bool,
    layout: &RasterizedLayout,
) {
    if let Some(state) = state.as_mut() {
        state.prepare_texture(super::ViewerTextureIdentity::rasterized(img), background);
        if show_controls {
            ImageLogicOps::apply_raster_pointer_input(ui, state, &layout.response);
        }
    }
}

pub(super) fn transform(
    state: &Option<&mut ViewerState>,
    show_controls: bool,
) -> (f32, egui::Vec2) {
    let transform = state.as_ref().filter(|_| show_controls);
    (
        transform.map_or(1.0, |state| state.zoom),
        transform.map_or(egui::Vec2::ZERO, |state| state.pan),
    )
}
