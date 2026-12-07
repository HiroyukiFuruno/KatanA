use crate::preview_pane::{ViewerState, ViewerTextureIdentity};
use eframe::egui;
use katana_core::markdown::svg_rasterize::RasterizedSvg;

use super::types::ImageLogicOps;

#[path = "image_raster_interaction.rs"]
mod interaction;
#[path = "image_raster_layout.rs"]
mod layout;
#[path = "image_raster_texture.rs"]
mod texture;

pub(super) const MIN_ZOOM: f32 = 0.1;
pub(super) const MAX_ZOOM: f32 = 10.0;

#[cfg(test)]
#[path = "image_raster_layout_tests.rs"]
mod layout_tests;

#[cfg(test)]
#[path = "image_local_layout_tests.rs"]
mod local_layout_tests;

pub(super) enum RasterizedInteraction<'a> {
    Hidden {
        state: Option<&'a mut ViewerState>,
    },
    Visible {
        state: Option<&'a mut ViewerState>,
        fullscreen_request: Option<&'a mut Option<usize>>,
    },
}

impl ImageLogicOps {
    pub(super) fn show_rasterized(
        ui: &mut egui::Ui,
        img: &RasterizedSvg,
        alt_text: &str,
        idx: usize,
        interaction: RasterizedInteraction<'_>,
        draw_background: impl FnOnce(&mut egui::Ui, egui::Rect, bool),
    ) -> egui::Rect {
        let (mut state, fullscreen_request, show_controls) = interaction.into_parts();
        let (layout, preview_background) =
            layout::RasterizedLayout::prepare(ui, img, show_controls, state.is_some());
        interaction::prepare(
            ui,
            &mut state,
            img,
            preview_background,
            show_controls,
            &layout,
        );
        let (zoom, pan) = interaction::transform(&state, show_controls);
        let texture_handle = texture::resolve_texture(
            ui,
            &mut state,
            img,
            idx,
            preview_background,
            should_replace_light_background(alt_text),
        );
        layout.paint(ui, texture_handle.id(), zoom, pan, draw_background);

        if show_controls && let Some(state) = state {
            let controls = layout.draw_controls(ui, state, fullscreen_request, idx);
            return layout.container_rect.union(controls);
        }

        layout.container_rect
    }
}

impl<'a> RasterizedInteraction<'a> {
    fn into_parts(
        self,
    ) -> (
        Option<&'a mut ViewerState>,
        Option<&'a mut Option<usize>>,
        bool,
    ) {
        match self {
            Self::Hidden { state } => (state, None, false),
            Self::Visible {
                state,
                fullscreen_request,
            } => (state, fullscreen_request, true),
        }
    }
}

fn should_replace_light_background(alt_text: &str) -> bool {
    alt_text == "ZenUML diagram"
}
