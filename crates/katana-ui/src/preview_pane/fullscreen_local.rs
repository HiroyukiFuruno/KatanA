use crate::preview_pane::{ViewerState, ViewerTextureIdentity};
use eframe::egui::{self, Vec2};
use std::path::Path;

use super::fullscreen::FULLSCREEN_PADDING;

const REPAINT_INTERVAL_MS: u64 = 16;

struct FullscreenFrame {
    blocker_rect: egui::Rect,
    background: egui::Color32,
    identity: ViewerTextureIdentity,
    identity_changed: bool,
}

fn begin_fullscreen_frame(
    ui: &mut egui::Ui,
    screen: egui::Rect,
    path: &Path,
    loader: &super::local_image_loader::LocalImageLoader,
    viewer_state: &mut ViewerState,
) -> FullscreenFrame {
    let panel_fill = ui.visuals().panel_fill;
    let background = crate::theme_bridge::ThemeBridgeOps::from_rgb(
        panel_fill.r(),
        panel_fill.g(),
        panel_fill.b(),
    );
    let identity = ViewerTextureIdentity::local_file_revision(path, loader.path_revision(path));
    let identity_changed = viewer_state.texture_identity != Some(identity);
    viewer_state.prepare_texture(identity, background);
    let (blocker_rect, response) =
        ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
    if response.hovered() {
        super::fullscreen::FullscreenInteraction::from_input(ui, &response).apply(viewer_state);
    }
    ui.painter().rect_filled(blocker_rect, 0.0, background);
    FullscreenFrame {
        blocker_rect,
        background,
        identity,
        identity_changed,
    }
}

fn resolve_fullscreen_texture(
    ui: &mut egui::Ui,
    frame: &FullscreenFrame,
    path: &Path,
    idx: usize,
    loader: &super::local_image_loader::LocalImageLoader,
    viewer_state: &mut ViewerState,
) -> Option<egui::TextureHandle> {
    let needs_texture = frame.identity_changed
        || viewer_state.texture.is_none()
        || viewer_state.texture_background != Some(frame.background);
    if !needs_texture {
        loader.retry_watch(path);
        return viewer_state.texture.clone();
    }
    let status = super::local_image_loader::LocalImageTexture::load_for_viewer(
        ui.ctx(),
        format!("local_image_{idx}"),
        path,
        frame.background,
        loader,
    );
    handle_fullscreen_texture_status(ui, frame, path, loader, viewer_state, status)
}

fn handle_fullscreen_texture_status(
    ui: &mut egui::Ui,
    frame: &FullscreenFrame,
    path: &Path,
    loader: &super::local_image_loader::LocalImageLoader,
    viewer_state: &mut ViewerState,
    status: super::local_image_loader::LocalTextureStatus,
) -> Option<egui::TextureHandle> {
    match status {
        super::local_image_loader::LocalTextureStatus::Ready(texture) => {
            texture.apply_to_viewer(viewer_state, frame.background, frame.identity);
            loader.release_active_image(path, frame.background);
        }
        super::local_image_loader::LocalTextureStatus::Pending => {
            show_fullscreen_pending(ui, frame.blocker_rect);
        }
        super::local_image_loader::LocalTextureStatus::Failed(error) => {
            viewer_state.texture = None;
            viewer_state.texture_source_size = None;
            viewer_state.texture_background = None;
            ui.label(&crate::i18n::I18nOps::get().preview.missing_image)
                .on_hover_text(error);
        }
    }
    viewer_state.texture.clone()
}

fn show_fullscreen_pending(ui: &mut egui::Ui, blocker_rect: egui::Rect) {
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(REPAINT_INTERVAL_MS));
    let loading = crate::widgets::LoadingPresentation::new(
        crate::widgets::LoadingState::Pending,
        crate::widgets::LoadingLabel::RenderingKind("image"),
    );
    crate::widgets::LoadingIndicator::show_in_rect(ui, &loading, blocker_rect);
}

fn paint_fullscreen_content(
    ui: &mut egui::Ui,
    frame: &FullscreenFrame,
    texture_handle: egui::TextureHandle,
    viewer_state: &mut ViewerState,
    dc_close: &str,
) -> bool {
    let size = viewer_state
        .texture_source_size
        .unwrap_or_else(|| texture_handle.size_vec2());
    let (image_area, controls_area) =
        crate::diagram_controller::DiagramControllerOps::image_and_controls_rects(
            frame.blocker_rect,
        );
    let avail = Vec2::new(
        (image_area.width() - FULLSCREEN_PADDING * 2.0).max(0.0),
        (image_area.height() - FULLSCREEN_PADDING * 2.0).max(0.0),
    );
    let base_scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
    let display_size = size * base_scale * viewer_state.zoom;
    let image_pos = image_area.center() - display_size / 2.0 + viewer_state.pan;
    ui.painter().with_clip_rect(image_area).image(
        texture_handle.id(),
        egui::Rect::from_min_size(image_pos, display_size),
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        crate::theme_bridge::WHITE,
    );
    crate::diagram_controller::DiagramControllerOps::draw_controls(ui, viewer_state, controls_area);
    super::fullscreen::render_fullscreen_close_button(ui, frame.blocker_rect, dc_close, 1.0)
}

pub(super) fn show_fullscreen_local(
    ctx: &egui::Context,
    path: &Path,
    dc_close: &str,
    viewer_state: &mut ViewerState,
    idx: usize,
    loader: &super::local_image_loader::LocalImageLoader,
) -> bool {
    loader.set_repaint_context(ctx);
    let screen = ctx.content_rect();
    let mut keep_open = true;
    egui::Area::new(egui::Id::new("fs_input_blocker"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let frame = begin_fullscreen_frame(ui, screen, path, loader, viewer_state);
            let Some(texture) =
                resolve_fullscreen_texture(ui, &frame, path, idx, loader, viewer_state)
            else {
                return;
            };
            if paint_fullscreen_content(ui, &frame, texture, viewer_state, dc_close) {
                keep_open = false;
            }
        });
    keep_open
}
