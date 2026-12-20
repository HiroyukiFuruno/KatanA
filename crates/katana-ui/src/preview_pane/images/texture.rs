use super::super::local_image_loader::{LocalImageLoader, LocalImageTexture, LocalTextureStatus};
use super::{
    IMAGE_LOADING_REPAINT_INTERVAL_MS, LocalImageLoadingContext, Vec2, ViewerState,
    ViewerTextureIdentity, egui,
};
type Texture = (egui::TextureHandle, Vec2);
pub(super) struct TextureRequest<'a> {
    pub path: &'a std::path::Path,
    pub loader: &'a LocalImageLoader,
    pub id: usize,
    pub preview_background: egui::Color32,
    pub loading_context: LocalImageLoadingContext,
}
impl TextureRequest<'_> {
    pub fn load(
        &self,
        ui: &mut egui::Ui,
        state: Option<&mut ViewerState>,
    ) -> Result<Option<Texture>, String> {
        let Self {
            path,
            loader,
            id,
            preview_background,
            ..
        } = *self;
        if let Some(state) = state {
            return self.for_viewer(ui, state);
        }
        match loader.texture(ui.ctx(), path, preview_background, id) {
            LocalTextureStatus::Ready(texture) => Ok(Some((texture.handle, texture.source_size))),

            LocalTextureStatus::Pending => {
                self.pending(ui);
                Ok(None)
            }
            LocalTextureStatus::Failed(error) => Err(error),
        }
    }
    fn pending(&self, ui: &mut egui::Ui) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(
                IMAGE_LOADING_REPAINT_INTERVAL_MS,
            ));
        let loading = crate::widgets::LoadingPresentation::new(
            crate::widgets::LoadingState::Pending,
            crate::widgets::LoadingLabel::RenderingKind("image"),
        );
        self.loading_context.show_indicator(ui, &loading);
    }
    fn for_viewer(
        &self,
        ui: &mut egui::Ui,
        state: &mut ViewerState,
    ) -> Result<Option<Texture>, String> {
        let Self {
            path,
            loader,
            preview_background,
            ..
        } = *self;
        let identity = ViewerTextureIdentity::local_file_revision(path, loader.path_revision(path));
        let identity_changed = state.texture_identity != Some(identity);
        state.prepare_texture(identity, preview_background);
        if identity_changed
            || state.texture.is_none()
            || state.texture_background != Some(preview_background)
        {
            self.refresh(ui, state, identity)?;
        } else {
            loader.retry_watch(path);
        }
        Ok(state.texture.clone().map(|texture| {
            let size = state
                .texture_source_size
                .unwrap_or_else(|| texture.size_vec2());
            (texture, size)
        }))
    }
    fn refresh(
        &self,
        ui: &mut egui::Ui,
        state: &mut ViewerState,
        identity: ViewerTextureIdentity,
    ) -> Result<(), String> {
        let Self {
            path,
            loader,
            id,
            preview_background,
            ..
        } = *self;
        match LocalImageTexture::load_for_viewer(
            ui.ctx(),
            format!("local_image_{id}"),
            path,
            preview_background,
            loader,
        ) {
            LocalTextureStatus::Ready(texture) => {
                loader.trace_texture_queued(path, texture.id());
                texture.apply_to_viewer(state, preview_background, identity);
                loader.release_active_image(path, preview_background);
            }
            LocalTextureStatus::Pending => self.pending(ui),
            LocalTextureStatus::Failed(error) => {
                state.texture = None;
                state.texture_source_size = None;
                state.texture_background = None;
                return Err(error);
            }
        }
        Ok(())
    }
}
