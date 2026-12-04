use crate::preview_pane::{ViewerState, ViewerTextureIdentity};
use eframe::egui::{self, Vec2};

use super::fullscreen::FULLSCREEN_PADDING;

const REPAINT_INTERVAL_MS: u64 = 16;

pub(super) fn show_fullscreen_local(
    ctx: &egui::Context,
    path: &std::path::Path,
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
            let panel_fill = ui.visuals().panel_fill;
            let background = crate::theme_bridge::ThemeBridgeOps::from_rgb(
                panel_fill.r(),
                panel_fill.g(),
                panel_fill.b(),
            );
            let identity =
                ViewerTextureIdentity::local_file_revision(path, loader.path_revision(path));
            let identity_changed = viewer_state.texture_identity != Some(identity);
            viewer_state.prepare_texture(identity, background);
            let (blocker_rect, response) =
                ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
            if response.hovered() {
                super::fullscreen::FullscreenInteraction::from_input(ui, &response)
                    .apply(viewer_state);
            }
            ui.painter().rect_filled(blocker_rect, 0.0, background);

            let texture_handle = if identity_changed
                || viewer_state.texture.is_none()
                || viewer_state.texture_background != Some(background)
            {
                let max_texture_side = ui.ctx().input(|input| input.max_texture_side);
                match loader.request_with_limit(path, background, max_texture_side) {
                    super::local_image_loader::LocalImageStatus::Ready(image) => {
                        let texture = super::local_image_loader::LocalImageTexture::load(
                            ui.ctx(),
                            format!("local_image_{idx}"),
                            image,
                        );
                        viewer_state.texture_source_size = Some(texture.source_size);
                        viewer_state.texture = Some(texture.handle);
                        viewer_state.texture_background = Some(background);
                        viewer_state.texture_identity = Some(identity);
                        loader.release_active_image(path, background);
                    }
                    super::local_image_loader::LocalImageStatus::Pending => {
                        ctx.request_repaint_after(std::time::Duration::from_millis(
                            REPAINT_INTERVAL_MS,
                        ));
                        let loading = crate::widgets::LoadingPresentation::new(
                            crate::widgets::LoadingState::Pending,
                            crate::widgets::LoadingLabel::RenderingKind("image"),
                        );
                        crate::widgets::LoadingIndicator::show_in_rect(ui, &loading, blocker_rect);
                    }
                    super::local_image_loader::LocalImageStatus::Failed(error) => {
                        viewer_state.texture = None;
                        viewer_state.texture_source_size = None;
                        viewer_state.texture_background = None;
                        ui.label(&crate::i18n::I18nOps::get().preview.missing_image)
                            .on_hover_text(error);
                    }
                }
                viewer_state.texture.clone()
            } else {
                loader.retry_watch(path);
                viewer_state.texture.clone()
            };

            let (texture_handle, width, height) = match texture_handle {
                Some(t) => {
                    let size = viewer_state
                        .texture_source_size
                        .unwrap_or_else(|| t.size_vec2());
                    (t, size.x, size.y)
                }
                None => return,
            };

            let (image_area, controls_area) =
                crate::diagram_controller::DiagramControllerOps::image_and_controls_rects(
                    blocker_rect,
                );
            let avail = Vec2::new(
                (image_area.width() - FULLSCREEN_PADDING * 2.0).max(0.0),
                (image_area.height() - FULLSCREEN_PADDING * 2.0).max(0.0),
            );
            let base_scale = (avail.x / width).min(avail.y / height).min(1.0);
            let size = Vec2::new(
                width * base_scale * viewer_state.zoom,
                height * base_scale * viewer_state.zoom,
            );
            let img_pos = image_area.center() - size / 2.0 + viewer_state.pan;
            ui.painter().with_clip_rect(image_area).image(
                texture_handle.id(),
                egui::Rect::from_min_size(img_pos, size),
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                crate::theme_bridge::WHITE,
            );
            crate::diagram_controller::DiagramControllerOps::draw_controls(
                ui,
                viewer_state,
                controls_area,
            );
            if super::fullscreen::render_fullscreen_close_button(ui, blocker_rect, dc_close, 1.0) {
                keep_open = false;
            }
        });

    keep_open
}
