use super::*;

pub(super) fn image_pipeline_snapshot(
    app: &KatanaApp,
    image_path: &std::path::Path,
) -> (u64, u64, u64, u64) {
    let pane = app
        .tab_previews
        .iter()
        .find(|tab| tab.path == image_path)
        .expect("image preview tab");
    let document_revision = app
        .state
        .document
        .open_documents
        .iter()
        .find(|document| document.path == image_path)
        .expect("image document")
        .revision;
    (
        pane.pane.session_generation,
        pane.hash,
        document_revision,
        pane.pane.local_image_loader.path_revision(image_path),
    )
}

pub(super) fn paint_loaded_local_image(
    app: &mut KatanaApp,
    context: &egui::Context,
    path: &std::path::Path,
) -> Option<egui::TextureId> {
    let pane = &mut app
        .tab_previews
        .iter_mut()
        .find(|tab| tab.path == path)
        .expect("image preview tab")
        .pane;
    if pane.viewer_states.is_empty() {
        pane.viewer_states
            .push(crate::preview_pane::ViewerState::default());
    }
    pane.local_image_loader.poll(context.cumulative_frame_nr());
    let raw_input = image_input();
    let mut output = context.run_ui(raw_input, |ui| {
        let _ = crate::preview_pane::ImageLogicOps::show_local_image(
            ui,
            path,
            0,
            &pane.local_image_loader,
            Some(&mut pane.viewer_states[0]),
            None,
            |_, _, _| {},
        );
    });
    output.textures_delta.clear();
    pane.viewer_states[0]
        .texture
        .as_ref()
        .map(egui::TextureHandle::id)
}

pub(super) fn wait_for_local_image_texture(
    app: &mut KatanaApp,
    context: &egui::Context,
    path: &std::path::Path,
    repaint_rx: &std::sync::mpsc::Receiver<(Instant, Duration)>,
) -> egui::TextureId {
    let deadline = Instant::now() + IMAGE_DEADLINE;
    loop {
        if let Some(texture) = paint_loaded_local_image(app, context, path) {
            return texture;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "local image did not become ready");
        let (requested_at, delay) = repaint_rx
            .recv_timeout(remaining)
            .expect("wait for image repaint callback");
        let scheduled_at = requested_at + delay;
        let wait = scheduled_at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
    }
}

fn image_input() -> egui::RawInput {
    egui::RawInput {
        max_texture_side: Some(MAX_TEXTURE_SIDE),
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, IMAGE_VIEWPORT)),
        ..Default::default()
    }
}

pub(super) fn repaint_context() -> (egui::Context, mpsc::Receiver<(Instant, Duration)>) {
    let context = egui::Context::default();
    let (repaint_tx, repaint_rx) = std::sync::mpsc::channel();
    context.set_request_repaint_callback(move |info| {
        let _ = repaint_tx.send((Instant::now(), info.delay));
    });
    (context, repaint_rx)
}

pub(super) const IMAGE_DEADLINE: Duration = Duration::from_secs(5);
const MAX_TEXTURE_SIDE: usize = 8192;
const IMAGE_VIEWPORT: egui::Vec2 = egui::vec2(640.0, 480.0);
