use eframe::egui;
use egui_kittest::Harness;
use katana_core::markdown::svg_rasterize::RasterizedSvg;
use std::sync::{Arc, Mutex};

use super::{
    ImageLogicOps, LayoutBounds, RASTER_IMAGE_INDEX, RasterizedInteraction, ViewerState,
    record_raster_bounds,
};

pub(super) fn build_rasterized_ui(
    viewport: egui::Vec2,
    image: RasterizedSvg,
    show_controls: bool,
    output: Arc<Mutex<Option<LayoutBounds>>>,
) -> Harness<'static> {
    let mut state = ViewerState::default();
    Harness::builder().with_size(viewport).build_ui(move |ui| {
        let mut image_bounds = None;
        let interaction = raster_interaction(show_controls, &mut state);
        let selection = ImageLogicOps::show_rasterized(
            ui,
            &image,
            "Mermaid diagram",
            RASTER_IMAGE_INDEX,
            interaction,
            |_, rect, _| image_bounds = Some(rect),
        );
        let following_cursor_y = ui.cursor().top();
        let following_widget = ui.separator().rect;
        record_raster_bounds(
            &output,
            image_bounds,
            selection,
            following_cursor_y,
            following_widget,
        );
    })
}

fn raster_interaction(show_controls: bool, state: &mut ViewerState) -> RasterizedInteraction<'_> {
    if show_controls {
        RasterizedInteraction::Visible {
            state: Some(state),
            fullscreen_request: None,
        }
    } else {
        RasterizedInteraction::Hidden { state: Some(state) }
    }
}
