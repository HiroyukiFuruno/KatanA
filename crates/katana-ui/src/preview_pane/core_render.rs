use egui_commonmark::CommonMarkCache;
use katana_core::preview::{ImagePreviewOps, PreviewSectionOps};

use super::types::*;

impl PreviewPane {
    pub fn full_render(
        &mut self,
        source: &str,
        md_file_path: &std::path::Path,
        cache: std::sync::Arc<dyn katana_platform::CacheFacade>,
        force: bool,
        diagram_concurrency: usize,
    ) {
        let preserved_fullscreen = self.prepare_markdown_surface(force);
        self.update_document_outline(source, md_file_path);
        let plan = self.build_render_plan(source, md_file_path, &cache, force);
        self.sections = plan.sections;
        self.section_lifecycle = plan.lifecycle;
        self.restore_local_fullscreen(preserved_fullscreen);
        super::diagram_cache::DiagramRenderCacheCoordinator::prune_document(
            &cache,
            md_file_path,
            &plan.active_diagrams,
        );

        self.run_render_jobs(plan.jobs, diagram_concurrency);
    }
    fn prepare_markdown_surface(
        &mut self,
        force: bool,
    ) -> Option<(std::path::PathBuf, ViewerState)> {
        self.clear_canvas_surface();
        self.document_surface = None;
        self.document_intake = None;
        self.document_failure = None;
        self.html_browser = None;
        let preserved_fullscreen = force.then(|| self.preservable_local_fullscreen()).flatten();
        if force {
            self.commonmark_cache = CommonMarkCache::default();
            self.viewer_states.clear();
            self.fullscreen_viewer_state.reset();
            self.fullscreen_image = None;
        }
        preserved_fullscreen
    }
    fn update_document_outline(&mut self, source: &str, md_file_path: &std::path::Path) {
        self.md_file_path = md_file_path.to_path_buf();
        let (outline_items, document_anchors) =
            katana_core::markdown::outline::MarkdownOutlineOps::extract_outline(source);
        self.outline_items = outline_items;
        self.anchor_map = crate::preview_pane::types::DocumentAnchorMapItem::from_document_anchors(
            &document_anchors,
        );
        self.document_anchors = document_anchors;
        self.local_image_loader.reset();
    }
    fn build_render_plan(
        &mut self,
        source: &str,
        md_file_path: &std::path::Path,
        cache: &std::sync::Arc<dyn katana_platform::CacheFacade>,
        force: bool,
    ) -> super::core_render_plan::RenderPlan {
        let (resolved, _) = ImagePreviewOps::resolve_image_paths(source, md_file_path);

        let raw = PreviewSectionOps::split_into_sections(&resolved);
        self.render_rx = None;

        self.session_generation += 1;
        let current_generation = self.session_generation;
        let mut plan = super::core_render_plan::RenderPlanBuilder::new(
            &resolved,
            md_file_path,
            cache,
            force,
            current_generation,
            raw.len(),
        );
        for (ordinal, section) in raw.iter().enumerate() {
            plan.push_section(section, ordinal);
        }
        plan.finish()
    }
    fn run_render_jobs(&mut self, jobs: Vec<RenderJob>, diagram_concurrency: usize) {
        if jobs.is_empty() {
            self.is_loading = false;
            return;
        }

        self.cancel_token
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let current_cancel_token = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.cancel_token = current_cancel_token.clone();

        self.is_loading = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.render_rx = Some(rx);

        let concurrency = diagram_concurrency.max(1);
        super::render_workers::spawn_render_workers(
            jobs,
            tx,
            current_cancel_token,
            self.repaint_ctx.clone(),
            concurrency,
        );
    }

    fn preservable_local_fullscreen(&self) -> Option<(std::path::PathBuf, ViewerState)> {
        let idx = self.fullscreen_image?;
        let RenderedSection::LocalImage { path, .. } = self.sections.get(idx)? else {
            return None;
        };
        let mut state = self.fullscreen_viewer_state.clone();
        state.texture = None;
        Some((path.clone(), state))
    }

    fn restore_local_fullscreen(&mut self, preserved: Option<(std::path::PathBuf, ViewerState)>) {
        let Some((path, state)) = preserved else {
            return;
        };
        let Some(idx) = self.sections.iter().position(
            |section| matches!(section, RenderedSection::LocalImage { path: current, .. } if current == &path),
        ) else {
            return;
        };
        self.fullscreen_image = Some(idx);
        self.fullscreen_viewer_state = state;
    }
}
