use eframe::egui;
use std::time::Instant;

use super::{
    FIRST_SETTLED_FRAME, ImageLogicOps, LocalImageLoader, NO_SETTLED_FRAMES, SETTLED_FRAME_STEP,
    STABLE_FRAMES, TRACE_IMAGE_INDEX, ViewerState, has_texture,
};

pub(super) fn settle_trace_frames(
    context: &egui::Context,
    path: &std::path::Path,
    loader: &LocalImageLoader,
    state: &mut ViewerState,
    deadline: Instant,
) {
    let mut settled = NO_SETTLED_FRAMES;
    let mut previous_texture = None;
    while settled < STABLE_FRAMES {
        assert!(
            Instant::now() < deadline,
            "real PNG trace pipeline deadline"
        );
        let texture = render_trace_frame(context, path, loader, state);
        if let Some(texture) = texture {
            settled = if previous_texture == Some(texture) {
                settled + SETTLED_FRAME_STEP
            } else {
                FIRST_SETTLED_FRAME
            };
            previous_texture = Some(texture);
        } else {
            settled = NO_SETTLED_FRAMES;
            previous_texture = None;
        }
        std::thread::yield_now();
    }
}

fn render_trace_frame(
    context: &egui::Context,
    path: &std::path::Path,
    loader: &LocalImageLoader,
    state: &mut ViewerState,
) -> Option<egui::TextureId> {
    loader.poll(context.cumulative_frame_nr());
    let mut output = context.run_ui(Default::default(), |ui| {
        let _ = ImageLogicOps::show_local_image(
            ui,
            path,
            TRACE_IMAGE_INDEX,
            loader,
            Some(state),
            None,
            |_, _, _| {},
        );
    });
    let texture = state.texture.as_ref().map(|texture| texture.id());
    if let Some(texture) = texture {
        assert!(
            output
                .shapes
                .iter()
                .any(|shape| has_texture(&shape.shape, texture))
        );
    }
    output.textures_delta.clear();
    texture
}
